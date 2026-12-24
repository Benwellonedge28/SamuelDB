---
document_id: "SDB-DOC-E4619AFC28BE5A6305F6"
title: "Rust contract: crates/samueldb-security/src/principal.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 16
package_revision: 251
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-security/src/principal.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/principal.contract.md"
implementation_path: "crates/samueldb-security/src/principal.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E4619AFC28BE5A6305F6-813FFB0E44","REQ-E4619AFC28BE5A6305F6-6D2BA34116","REQ-E4619AFC28BE5A6305F6-R153-01","REQ-E4619AFC28BE5A6305F6-R153-02","REQ-E4619AFC28BE5A6305F6-R155-01","REQ-E4619AFC28BE5A6305F6-R156-01","REQ-E4619AFC28BE5A6305F6-R157-01","REQ-E4619AFC28BE5A6305F6-R157-02","REQ-E4619AFC28BE5A6305F6-R161-01","REQ-E4619AFC28BE5A6305F6-R163-01","REQ-E4619AFC28BE5A6305F6-R215-01","REQ-E4619AFC28BE5A6305F6-R225-01","REQ-E4619AFC28BE5A6305F6-R240-01","REQ-E4619AFC28BE5A6305F6-R242-01","REQ-E4619AFC28BE5A6305F6-R243-01","REQ-E4619AFC28BE5A6305F6-R245-01","REQ-E4619AFC28BE5A6305F6-R250-01","REQ-E4619AFC28BE5A6305F6-R251-01"]
test_ids: ["TEST-E4619AFC28BE5A6305F6-A2E94225D0","TEST-E4619AFC28BE5A6305F6-55116AEEF9","TEST-E4619AFC28BE5A6305F6-3C46EDE415","TEST-E4619AFC28BE5A6305F6-R153-01","TEST-E4619AFC28BE5A6305F6-R153-02","TEST-E4619AFC28BE5A6305F6-R155-01","TEST-E4619AFC28BE5A6305F6-R156-01","TEST-E4619AFC28BE5A6305F6-R157-01","TEST-E4619AFC28BE5A6305F6-R157-02","TEST-E4619AFC28BE5A6305F6-R161-01","TEST-E4619AFC28BE5A6305F6-R163-01","TEST-E4619AFC28BE5A6305F6-R215-01","TEST-E4619AFC28BE5A6305F6-R225-01","TEST-E4619AFC28BE5A6305F6-R240-01","TEST-E4619AFC28BE5A6305F6-R242-01","TEST-E4619AFC28BE5A6305F6-R243-01","TEST-E4619AFC28BE5A6305F6-R245-01","TEST-E4619AFC28BE5A6305F6-R250-01","TEST-E4619AFC28BE5A6305F6-R251-01"]
referenced_requirement_ids: ["F21","F22","F23","F70"]
prior_document_sha256: "dd17634613d623436ed874498945dd2adc4253ed7b2451ec22487663b31c4fc1"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "94111631ea910c764beb960d20ddb95b61cc393a1984868d6d616d98a60e3a2b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E4619AFC28BE5A6305F6-813FFB0E44","REQ-E4619AFC28BE5A6305F6-6D2BA34116"],"dependency":["TEST-E4619AFC28BE5A6305F6-3C46EDE415"],"verification":["TEST-E4619AFC28BE5A6305F6-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-E4619AFC28BE5A6305F6-R153-01","test":"TEST-E4619AFC28BE5A6305F6-R153-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R153-02","test":"TEST-E4619AFC28BE5A6305F6-R153-02","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R155-01","test":"TEST-E4619AFC28BE5A6305F6-R155-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R156-01","test":"TEST-E4619AFC28BE5A6305F6-R156-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R157-01","test":"TEST-E4619AFC28BE5A6305F6-R157-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R157-02","test":"TEST-E4619AFC28BE5A6305F6-R157-02","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R161-01","test":"TEST-E4619AFC28BE5A6305F6-R161-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R163-01","test":"TEST-E4619AFC28BE5A6305F6-R163-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R215-01","test":"TEST-E4619AFC28BE5A6305F6-R215-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R225-01","test":"TEST-E4619AFC28BE5A6305F6-R225-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R240-01","test":"TEST-E4619AFC28BE5A6305F6-R240-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R242-01","test":"TEST-E4619AFC28BE5A6305F6-R242-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R243-01","test":"TEST-E4619AFC28BE5A6305F6-R243-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R245-01","test":"TEST-E4619AFC28BE5A6305F6-R245-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R250-01","test":"TEST-E4619AFC28BE5A6305F6-R250-01","status":"NotRun"},{"requirement":"REQ-E4619AFC28BE5A6305F6-R251-01","test":"TEST-E4619AFC28BE5A6305F6-R251-01","status":"NotRun"}]
r250_prior_document_sha256: "871041cff362750e675a084cfdaedd37834d0e4737f774492ac676fbcc8d8c57"
r251_prior_document_sha256: "afc4dd3c0f20ded3259ea0c2887c2d9aa2b4738126f453ffa3e5d9a87f02d05c"
---

# Rust contract: crates/samueldb-security/src/principal.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/principal.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated issuer/subject proof, protocol binding, audience, time window and scope → opaque principal plus credential/policy epoch

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate trusted issuer, audience, expiration and session/TLS binding before principal creation; canonicalize identity with issuer and tenant, never accept claimed authorizations from client data.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unauthenticated; CredentialExpired; AudienceMismatch; PolicyDenied externally masked.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same subject spelling from different issuers results in distinct principal IDs; an expired/revoked token cannot start work even on reused connection.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Attribute provenance and reclassification (R079)

Bind facts to typed issuer, tenant/subject, source generation and expiry. Same identity spelling under different issuer/tenant is distinct; user-submitted attributes never override verified issuer facts.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**BindPrincipal(verified subject assertion, live transport/session binding, current issuer and audience context) → opaque subject evidence or nondisclosing refusal.** Validate end-to-end claim binding before constructing subject handle; no session grant arises until separate policy checks. Same display subject with different issuer fails identity equality; stale issuer trust does not leave an authenticated partial profile.

## Paired interface R089 · O02

[Integration rule O02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o02) · [Counterpart](../../../crates/samueldb-protocol/src/handshake.contract.md).

**O02 producer → protocol Handshake (crates/samueldb-protocol/src/handshake.rs).** Verify assertion, current issuer/audience and transport transcript binding, then supply opaque principal evidence or safe refusal, not session authority. Reused assertion whose transport binding differs yields no evidence; private claims are disposed before emitting any refusal.

## Implementation acceptance R097-OPS-30

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D30.** Same display subject S occurs in two issuer contexts. Current trusted issuer, audience and transport binding produces opaque principal for its exact immutable subject; same assertion at another audience or transport cannot reuse it. Zero partial principal scope on refusal and all token parsing references are released.

## End-to-end schedule R099-O02-1

[Implementation schedule O02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o02) · [Step 2](../../../crates/samueldb-server/src/session.contract.md#end-to-end-schedule-r099-o02-2) · [Step 3](../../../crates/samueldb-server/src/session_manager.contract.md#end-to-end-schedule-r099-o02-3). Documentary acceptance only; not executed.

**O02 · Bind subject.** Current issuer, audience and connection generation G verify immutable subject S. A matching display name or replay of the prior transport assertion at G+1 cannot reconstruct this evidence. Retire private assertion and transcript refs when binding fails; no policy grant is issued here.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Principal binding sign-off.** Observe independently verified issuer, audience, transport generation and subject evidence separately from authorization outcome. Same display subject from different issuer or stale transport cannot bind as current identity and yields zero ready session/context. No authentication trace may publish private token or raw asserted claim data.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Receive independently verified credential/issuer/audience and live transport binding through the approved host/server path, then construct opaque PrincipalContext or nondisclosing refusal. Provide subject evidence only to separate policy authorization, never a ready-session or effect grant. Missing current trust or exact binding refuses without ambient identity lookup or global display-alias equivalence.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Wrong trust/audience, stale session generation or unproved subject refuses without partial principal context or ready scope. A later successful authentication under current scope is not an extension of stale binding. Discard private assertion state, reacquire proved current transport/subject binding, and obtain separate current permissions before resuming owner operations.

## Master clause reconciliation R118 M20-003

[Pinned master clause M20-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1057-L1057) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m20-003). Reviewed-partial; design only, runtime NotRun.

Bind local synthetic identity and an authenticated W1 principal to separate qualification bases, even when subject strings match. Principal equivalence requires verified issuer, stable subject and scoped boundary identity under current policy; a user's display name or local fixture principal cannot authenticate a remote credential. Renewed trust must not retroactively validate pre-renewal requests lacking identity evidence.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V local qualification covers only admitted synthetic typed scope. A hosted W1 principal needs separate trusted issuer/audience, transport binding and current claim/credential evidence, with cross-binding negative control. Missing verified identity or applicability must refuse further admission; local test identities and successful bearer parsing do not qualify remote principals.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Identity proof is delivered by independently qualified host/server composition under security's allowed core/types/resource/platform/error seams, not direct protocol/server/client dependency or own network handshake. Produce scoped PrincipalContext for later authorization only. Missing exact credential/transport evidence refuses without ambient credential reads or borrowing prior session context.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Admit opaque explicitly supplied G1-V local test context and separately pass same display text without trusted owner scope. Owner handle registry independently shows only the first can enter supported route, and neither path opens credential providers or network. This verifies synthetic binding/nonforgeability within fixture, not issuer authentication, W1 session readiness or real credential acceptance.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-019 · ScopedPrincipalEvidence](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-019)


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/principal.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L99: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E4619AFC28BE5A6305F6-813FFB0E44 | 12 | requirement_group |
| REQ-E4619AFC28BE5A6305F6-6D2BA34116 | 17 | requirement_group |
| TEST-E4619AFC28BE5A6305F6-A2E94225D0 | 22 | evidence_group |
| TEST-E4619AFC28BE5A6305F6-55116AEEF9 | 55 | evidence_group |
| TEST-E4619AFC28BE5A6305F6-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: **BindPrincipal(verified subject assertion, live transport/session binding, current issuer and audience context) → opaque subject evidence or nondisclosing refusal.** Validate end-to-end claim binding before constructing subject handle; no session grant arises until separate policy checks. Same display subject with different issuer fails identity equality; stale issuer trust does not leave an authenticated partial profile. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate trusted issuer, audience, expiration and session/TLS binding before principal creation; canonicalize identity with issuer and tenant, never accept claimed authorizations from client data.; existing IDs REQ-E4619AFC28BE5A6305F6-813FFB0E44, REQ-E4619AFC28BE5A6305F6-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: **Dependency/authority guard:** Identity proof is delivered by independently qualified host/server composition under security's allowed core/types/resource/platform/error seams, not direct protocol/server/client dependency or own network handshake. Produce scoped PrincipalContext for later authorization only. Missing exact credential/transport evidence refuses without ambient credential reads or borrowing prior session context.; existing IDs TEST-E4619AFC28BE5A6305F6-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: **Failure decisions:** Wrong trust/audience, stale session generation or unproved subject refuses without partial principal context or ready scope. A later successful authentication under current scope is not an extension of stale binding. Discard private assertion state, reacquire proved current transport/subject binding, and obtain separate current permissions before resuming owner operations. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R131; L96: **First-build evidence:** Admit opaque explicitly supplied G1-V local test context and separately pass same display text without trusted owner scope. Owner handle registry independently shows only the first can enter supported route, and neither path opens credential providers or network. This verifies synthetic binding/nonforgeability within fixture, not issuer authentication, W1 session readiness or real credential acceptance.; existing IDs TEST-E4619AFC28BE5A6305F6-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E4619AFC28BE5A6305F6-813FFB0E44, REQ-E4619AFC28BE5A6305F6-6D2BA34116 and existing verification identifiers TEST-E4619AFC28BE5A6305F6-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

BindPrincipal verifies issuer/subject, exact audience, current validity and transport transcript binding, yielding opaque subject evidence.

Controlling and related design paths: [authorization.contract.md](authorization.contract.md) · [handshake.contract.md](../../samueldb-protocol/src/handshake.contract.md).

### Normative behaviour and paired acceptance

**REQ-E4619AFC28BE5A6305F6-R153-01.** Principal equality MUST include trusted issuer and tenant, not display subject alone.

**TEST-E4619AFC28BE5A6305F6-R153-01 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R153-01).** NotRun: Issue identical subject name from two admitted issuers within distinct tenants; assert distinct principal identities and noninterchangeable evidence.

**REQ-E4619AFC28BE5A6305F6-R153-02.** Reused assertion MUST be refused when actual transport binding does not match.

**TEST-E4619AFC28BE5A6305F6-R153-02 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R153-02).** NotRun: Replay still-unexpired assertion from transport transcript T1 on T2; assert no principal evidence and no session authorization.

### Applicability and remaining decisions

Principal proves identity, not permission to perform an action.

**Open before D4:** Supported authentication profile and transcript verification remain to be demonstrated.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 155 — G1-V semantic reconciliation

R153 issuer and transport claim requirements are conditional on a separately qualified hosted or cryptographic principal profile. G1-V requires explicitly supplied opaque local synthetic principal/grant bound to the in-process incarnation and local tenant/scope, not trust in an issuer credential, transport transcript or display name. Do not start credential lookup, transport, key custody or remote authentication to synthesize a local principal. The host-supplied opaque context does not imply cryptographic identity, access to another incarnation or permission independent of the local grant.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [authorization.contract.md](authorization.contract.md) · [context.contract.md](../../samueldb-core/src/context.contract.md).

**REQ-E4619AFC28BE5A6305F6-R155-01.** G1-V local principal admission MUST bind supplied opaque context to its exact admitted incarnation and local scope without requiring hosted issuer or transcript data.

**TEST-E4619AFC28BE5A6305F6-R155-01 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R155-01).** NotRun: Admit an injected synthetic principal for local incarnation I1, close and create I2 with the same display name and tenant spelling. Submitting the obsolete I1 context to I2 must refuse before owner dispatch; a newly admitted I2 context succeeds for its allowed local read. Credential, network and key-provider spy counts stay zero for both paths.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

G1-V uses Rust-private opaque local admission evidence and owner-created context, not a caller-supplied display ID as authority. Trusted embedding host supplies its admitted typed context for exact open request, synthetic tenant and namespace main scope and allowed action set; only the existing core/authorization owner validates that evidence and constructs a bound local principal after assigning fresh process-local incarnation identity under owner synchronization. No public raw-ID constructor, serde/deserialize implementation, public fields, Default, or arbitrary Clone on authority-bearing grant. Metadata/projection may be copied but grants are owned or scoped borrowed only under owner control; a borrowed scope cannot outlive its owner. Incarnation identity uses checked monotonic owner issue sequence with exhaustion refusal and is not a credential/security claim across restart. Handle/current-generation validation consults trusted owner state; stale or wrong-scope raw identifiers cannot reconstruct evidence. No hosted issuer, transport transcript, credential lookup or cryptographic identity presumed. Existing private owner registry/storage allocation must itself be the qualified admitted bounded allocation path.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [context.contract.md](../../samueldb-core/src/context.contract.md) · [database_id.contract.md](../../samueldb-core/src/database_id.contract.md) · [authorization.contract.md](authorization.contract.md) · [admission.contract.md](../../samueldb-resource/src/admission.contract.md).

**REQ-E4619AFC28BE5A6305F6-R156-01.** Native G1-V authority-bearing principal/grant MUST not be constructible from public descriptor-shaped data and MUST bind exact scope/incarnation.

**TEST-E4619AFC28BE5A6305F6-R156-01 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R156-01).** NotRun: Compile negative fixture attempting to build authority using public display ID, raw incarnation integer or Clone/default/deserialize; no public constructor/trait available. In runtime synthetic fixture admit legitimate host context I1, close and open I2, attempt stale I1 grant and descriptor copied from I2; both unauthorized before payload, only fresh opaque I2 scoped context admits. No hosted credential or network calls.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

Read the R156 builder's validated synthetic local principal in ValidatedOpenContext as trusted owner-supplied pre-open scope/action evidence, not a live database-bound principal or a public authority token. Builder may validate inert evidence and qualified descriptor while no instance exists. Only existing core/authorization owner at successful scoped OpenVolatile binds that evidence to the freshly issued checked process-local incarnation and current scope revision; only that matching live binding qualifies future operation permit. A registry or profile descriptor, candidate prior-to-open identity and public synthetic tenant/name are not admission. Failed open produces no live binding; same-label fresh instance must receive fresh owner-issued identity. The host context is synthetic/trusted for this admitted local reference, not ambient credential lookup or hosted identity. Current authority is rechecked before protected access and final publication via approved operation owner evidence; foreign or closed context refuses without existence disclosure.

Controlling design references: [database_builder.contract.md](../../samueldb-core/src/database_builder.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-E4619AFC28BE5A6305F6-R157-01.** Pre-open context MUST remain inert and distinct from the live incarnation-bound principal; only a successful owner-authorized open may bind it to an operation permit.

**TEST-E4619AFC28BE5A6305F6-R157-01 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R157-01).** NotRun — Validate candidate context for synthetic tenant/main and then force unsupported or failed open; no live principal or usable permit appears. Open explicit eligible volatile profile afterward and bind fresh incarnation only.

**REQ-E4619AFC28BE5A6305F6-R157-02.** A matching synthetic label or copied pre-open/old projection MUST not authorize a different live incarnation.

**TEST-E4619AFC28BE5A6305F6-R157-02 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R157-02).** NotRun — Open A and B with same display tenant/main, close A, present old principal evidence to B. Denied before lookup or reserve; B remains unchanged. Native test probes cannot construct private binding from public descriptor.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

For D1C-ID1 construct only an owner-validated inert local synthetic principal reference under exact admitted StoreID-derived tenant and currently supported lifecycle scope. The reference contains no credential, hosted issuer or protocol binding; equal labels or raw ID values do not confer permission. Keep principal identity distinct from tenant/client/operation-key/transaction and runtime incarnation. Historical Resolve checks current admitted principal scope against exact original identity via permission/authorization; do not reuse old principal handle as live proof. No authentication provider or new serialization format.

Controlling design references: [authorization.contract.md](authorization.contract.md) · [permission.contract.md](permission.contract.md) · [policy.contract.md](policy.contract.md) · [identity.contract.md](../../samueldb-core/src/identity.contract.md).

**REQ-E4619AFC28BE5A6305F6-R161-01.** MUST distinguish provisioned synthetic principal identity from current scope and from raw operation-key knowledge.

**TEST-E4619AFC28BE5A6305F6-R161-01 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R161-01).** Proposed NotRun: two inert principals share label but distinct admitted tenant descriptors; verify current scoped identity mismatch refuses the foreign key reference without exposing prior observation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected-candidate defensive authority boundary only. Preserve each existing profile. No new policy grammar, cryptographic mechanism, dependency edge, data effect or release authority.

Controlling design references: [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-E4619AFC28BE5A6305F6-R163-01.** MUST bind principal and declared purpose to the independently supplied current grant and existing scoped authority, not to archive bytes, archived operator identity, or a mutable provider display alias. Delegated custody does not imply restoration release.

**TEST-E4619AFC28BE5A6305F6-R163-01 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R163-01).** NotRun: Supply the same principal display name under two distinct custody domains; grant belongs to the first only. Second sees no protected data, prior receipt or active release.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 215 — Exact admitted type capability context

**REQ-E4619AFC28BE5A6305F6-R215-01.** When and only when the host declares Q0 field policy, the successful original open-binding path MUST capture the actual admitted `TypeContext::from_effective(context.capabilities().effective())` and retain it privately in the bound non-cloneable local principal. Validate optional Q0 policy with the original metered grant. A fake equal layout ID, foreign capability descriptor, copied type context, caller identity or display label is never authority. The exact current operation permit and live incarnation remain independently required. No principal constructor, serialization, dynamic credentials or additional graph edge. Baseline no-Q0 path MUST retain prior behavior.

**TEST-E4619AFC28BE5A6305F6-R215-01.** Actual standalone fixture admits two genuine separate Core/Registry instances with common local scope and different selected capability descriptors; a layout structurally built over the current identity but carrying the foreign type context refuses both initial field preauthorization and later recheck. Ordinary current principal actions and cleanup continue. Full provider pin/attempt/release evidence remains NotRun.

This scoped local implementation candidate does not qualify the complete Q0 profile or alter previous source/path/owner decisions. Broad runtime evidence remains NotRun.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-E4619AFC28BE5A6305F6-R225-01: Bind the selected policy only under the original admitted open projection and valid request ledger, with exact host-root/instance, store, scope, provider generation and Open permission. Each subsequent attempt revalidates current durable scope, original instance and live authorization; wrong tenant, incarnation, policy revocation or ledger is refused.

TEST-E4619AFC28BE5A6305F6-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-E4619AFC28BE5A6305F6-R240-01.** Do not turn existing DurablePrincipal bound to live OpenPermit into archive principal. Proposed opaque HistoricalReadAuthority obtained from separately approved static host source binding and original current policy; no same-label/same StoreID substitution, no caller-constructed authority. Current rights precheck before protected origin/descriptor lookup; lifetime tied to original Core attempt/lease.

**TEST-E4619AFC28BE5A6305F6-R240-01 (NotRun; verifies REQ-E4619AFC28BE5A6305F6-R240-01).** Wrong live/open permit, foreign root/provider/incarnation/tenant, copied policy tuple or expired pin refuse even equal archive bytes.

Controlling proposal: [Temporal master](../../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.


## Revision 242 — Historical owner enrollment prerequisite (held)

**REQ-E4619AFC28BE5A6305F6-R242-01.** The selected current DurablePrincipal checks exact original Registry root, incarnation, provider generation, StoreID and DurableScope, actual Core DurableAttempt and original Resource attempt lineage, before its action/object authorization. The Rev242 independent selected host fixture verifies refusal of a foreign same-label current principal on another actual Core Registry root, even sharing a ResourceLedger, and unrelated same-ledger admission; this establishes no historical source identity or current history permission. Existing DurablePrincipal cannot be widened into a historical principal.

Proposed typed owner enrollment, pending exact Core/Registry/host review: a distinct Security HistoricalPrincipal<'policy,'host,'ledger> retains a private borrow to its immutable approved historical policy, original opaque Core HistoryPolicySlot<'host,'ledger> and the enrolled source root/lease binding under the same original slot. No public new() from copied ids, boolean conformance facts, generic provider, historical descriptor, policy digest or ordinary durable Get/Scan. A local host's reviewed historical static binding is the sole enrollment caller; it must present a Core-issued consumed one-use HistoryPolicyEnrollment token bound to the exact root, source identity and policy epoch, then install the immutable Security owner into that original Core slot. Core cannot depend on Security; the independently reviewed trusted host composition owns this cross-owner linkage. No consumer may use the candidate to mint a slot. Until this typed enrollment exists, do not expose HistoricalPrincipal or any authority constructor.

**TEST-E4619AFC28BE5A6305F6-R242-01 (NotRun documentary obligation; verifies REQ-E4619AFC28BE5A6305F6-R242-01).** Actual selected current root/lineage fixture, same-label foreign root and denied action, then future actual history enrollment foreign source/lease/root, mismatched principal/generation or replayed token refuses before source lookup; full historical proof NotRun.

Earlier contract body preserved. Actual local verification evidence is separate; historical integration and production qualifications remain held.


## Revision 243 — Exact original principal binding for selected counted fixture

**REQ-E4619AFC28BE5A6305F6-R243-01.** Add private check_historical_fixture_identity on existing DurablePrincipal. Verify current original policy, same actual Core Registry root/incarnation, provider/generation, StoreID and DurableScope. Never inspect or inherit live DurableAction Get/Scan bits for history. Current ordinary policy remains a distinct identity-owner prerequisite checked before precheck, not a shared historical gate. For production co-revocation of ordinary and history permissions, the reviewed shared epoch adapter remains a separate prerequisite.

**TEST-E4619AFC28BE5A6305F6-R243-01 (NotRun documentary obligation; verifies REQ-E4619AFC28BE5A6305F6-R243-01).** Actual distinct Registry roots with equal copied labels, independent original principals and same ledger: foreign principal cannot bind original slot, unrelated grant/slot refuses, existing current policy tests unchanged.

Older contract body preserved. Local scoped actual verification evidence is separate; no production qualification.


## Revision 245 — Immutable identity separated from current owner status for observed refusal

**REQ-E4619AFC28BE5A6305F6-R245-01.** Split private check_historical_fixture_identity from historical_fixture_owner_current so the caller verifies exact immutable original Registry root/incarnation/provider/store/tenant-client scope and exact granted attempt/slot and resource lineage before a genuine current ordinary identity-owner revoke can mirror to original history fixture gate. Binding requires current original owner; it cannot propagate foreign or stale policy as mutation. Ordinary DurableAction bits and original current Get/Scan not widened. Historical authority remains separate diagnostic owner; full production policy-slot attachment/revocation atomicity still held.

**TEST-E4619AFC28BE5A6305F6-R245-01 (NotRun documentary obligation; verifies REQ-E4619AFC28BE5A6305F6-R245-01).** Independent actual source lease/owner fixture old current revoke before and after preparation; invalid unrelated grant, prepared marker or insufficient grant may not poison genuine original slot. Previous exact foreign Registry and independent rights tests unchanged.

Earlier contract body preserved. Actual local verification evidence is separate; no production qualification.

### Rev250 — actual original open basis for inert historical policy metadata

**REQ-E4619AFC28BE5A6305F6-R250-01.** DurablePrincipal::validate_historical_policy_basis borrows actual original Core DurableOpenPermit and independently admitted original grant lineage. Verify exact original Registry instance/root/incarnation, provider/generation/StoreID, current ordinary principal and scope, source metadata's matching owner/store/scope/provider/generation and matching principal label, then charged inert HistoricalReadPolicy request compatibility and current ordinary policy status again. Same-label foreign root, wrong provider metadata or unrelated grant cannot bind. No source identity pointer/lease is minted, no ordinary history action or disclosure is returned; source/extent bytes remain metadata until independently qualified actual owner lease, actual co-serialized history policy enrollment/current/release gate remains architectural prerequisite. Ordinary DurablePolicy revoke remains current mode3 owner status, not history transfer authorization.

**TEST-E4619AFC28BE5A6305F6-R250-01 (NotRun documentary obligation).** Actual independently adopted Core/Registry static host open permit: exact original inert basis succeeds, unrelated same-ledger grant denies zero charge, same-label foreign independent principal/Registry root denies, wrong provider source metadata denies, actual ordinary policy revoke before initialization completion refuses current validation and initialization; synthetic recovery proof only, no physical source/runtime history output.

### Rev251 — actual original open source basis, not restore authorization

**REQ-E4619AFC28BE5A6305F6-R251-01.** DurablePrincipal::validate_restore_source_basis requires exact original current Core open invocation, original grant lineage, same independently retained original Registry root/instance/incarnation, provider/qualification generation, StoreID and scope, current original source policy principal label plus exact source metadata scope and independent restore source rights check; actual old ordinary owner current before and after charged validation. Same-label foreign root, unrelated same-ledger grant and copied wrong-provider/source authority metadata deny. The method only checks inert source-role metadata where original open context exists. It cannot grant archived source export/restore, prove physical root/writer/cut, authorize create/import/relocation, or establish current independent archive owner where a source is offline. Actual independently qualified source/export grant and independently issued target identity/current create/write scope, Governance and external CAS/fences required before target work; no target binding presumed from source open, no co-serialized production revocation.

**TEST-E4619AFC28BE5A6305F6-R251-01 (NotRun documentary obligation).** Actual Core/Registry static owner open fixture: current exact original source basis matches; missing independently scoped export, unrelated exact-ledger grant, wrong provider, same-label other admitted root reject, old current ordinary owner revoked prior to initialize completion refuses; no target/provider or ordinary data effects. Synthetic recovery proof only, not physical authorization.

## Rev258 genuine selected private authority binding

`DurablePrincipal::bind_private_settlement` MUST use the actual original selected `PrivateSettlementPermit` and independently supplied exact reviewed private policy scope, same original live host root/incarnation/provider/generation, exact original StoreID and complete original scope/operation, exact permit lineage and successor provider/generation, owner-minted settlement identity and complete basis bytes. The new distinct successor generation is checked. Policy accepts only one binding; owner-bound private authority is opaque, non-copyable and rechecks the same selected permit and current ordinary/independent private revocation at subsequent owner boundaries, before transfer. No public permit, ordinary operation, actual physical evidence, claim transfer, resource release or independently qualified successor writer. Current local check is not atomic with a future external publication or production authority; static selected owner coordinates it with the prescribed private handoff gates. Test genuine selected callback, foreign root/ledger/permit, changed plan/basis and stale current policy, revoked original or independent private grant, repeated binding refusal.

## Rev259 actual selected successor policy binding

`BoundPrivateExecutionPolicy::bind` MUST use the genuine selected `PrivateSuccessorPermit`, exact original and fresh successor actual identities projected to the independently held same host root, same selected attempt lineage. Refuse old identity, foreign root/ledger, wrong source/target and original/next operation, provider/generation, exact settlement ID, complete owner-reviewed plan and full retained S4 record. Independently provisioned successor scope current and admission right required; bind once; cannot derive from old DurablePrincipal, old settlement policy or source/archive rights. The opaque bound authority rechecks exact current permit and revocation immediately before private qualification. `check_dispatch_precondition` checks only separate future-dispatch policy in this same genuine S5 scope; it does not dispatch or admit a writer and cannot be reused as a future attempt authority. Actual future dispatch must independently recheck own current new permit. Negative controls: forged construction, old/foreign identity, wrong original/next/basis/record, independent revoked policy and missing purpose; positive genuine actual local selected host. No production authority.

## Rev260 actual selected private dispatch authorization

`BoundPrivateExecutionPolicy::check_dispatch_preflight` MUST accept only a genuine current Prepared private dispatch permit and independently reviewed exact live successor policy; it does not issue or consume actual authority. `authorize_dispatch` MUST accept only genuine DispatchPending permit, exact fresh successor and original same-root instances, provider/generation, target StoreID and exact original/first next op, nonzero fresh child, scope/actor/policy revision, settlement identity, complete original S4 record and plan bytes plus reviewed digest, same selected attempt lineage, separate current dispatch entitlement, and one-use policy marker. No old S5 permit, prior action, original/source policy or raw labels. Retain actual opaque borrowed permit/policy only, private Ready→Armed→Observed checks or sticky refusal after entry; arm immediately before first possible effect, recheck current authority and selected pending permit again before positive actual outcome. Revocation/changed scope, foreign grant/owner, invalid phase/order/reuse fail closed. Post-effect refusal does not infer absence, abort, replacement, retry, or clear original debt. Core/Registry maintain selected operation state and actual owner separately proves append, barrier, complete replay and accounting before any private terminal; no public receipt or ordinary admission. Test actual selected callback, wrong phase, stale/foreign/changed/repeated requests, independent rights and late revoke under actual possible effect.

## Rev261 independent exact known-row owner binding

Bind current independently provisioned policy once during a genuine selected Recovery invocation of the actual current fresh row owner, projecting both old and current identities onto the same independently held root. Match original and committed operation, scope, StoreID, old and fresh instance/provider/generation, actual child and lineage, immutable settlement record, original basis and exact actual row terminal following prior coordinates. Compare independently current observed postimage to independently reviewed expected complete bytes; Security does not generate or prove it. Recovery recheck is phase-specific; retirement authorization is separately one-use after actual selected retirement gate and rechecked under same policy before effect and final positive owner observation. Mismatched roots/grants/phase/coordinates/basis, stale actor/revision and revocation refuse. Old known outcome remains inert and unchanged; no loss of original retained debt, no new ordinary or private next operation authority, no inferred abort/retry. Unknown remains fenced by its actual owner.

## Rev262 independent retired-plan current binding

Bind only a genuine selected private plan disposition permit of the exact retired row owner. Project old and retired instance identities onto the same independently retained root; match both owner generations, scopes, exact original and previously committed row operations, terminal and predecessor coordinates, original settlement record/full basis and exact fresh attempt lineage. Independently provisioned policy compares complete physical post-retirement bytes and exact complete-vs-remaining typed roster observed by trusted static Native/Transaction owner. One-use binding and current recheck after independent owner observations; stale, changed, foreign, wrong actor/revision or revoked policy denies the new classification but never rewrites or repeats the original known row. The next operation, if any, remains inert and cannot be dispatched by this authority. Publication and production remain unqualified.

## Rev263 exact fresh current owner binding

The actual selected Core next-owner permit distinguishes original create instance, retired prior row owner and new independent current runtime owner. Project all three genuine identities onto the same independent retained root; match original and predecessor provider/generation, current separately reviewed provider/generation, fresh lease incarnation, original/previous/future exact operations and terminal coordinates, complete original plan basis, previous S4 record, exact canonical next record, classified counts and fresh current attempt lineage. One-use independent policy binding with current exact scope, then recheck actual independent Native physical and Transaction typed evidence before positive qualification. Previous policy rights are inert provenance. Revocation after prior known review cannot alter the prior outcome, but current refusal preserves exact pending original/fresh claim and custody obligations and never authorizes dispatch, new operation, ordinary writer or publication.

## Rev264 exact current second dispatch binding

Bind the newly provisioned dispatch policy during genuine selected Prepared using three distinct rooted instance identities, exact persisted original and previous operations, next canonical operation and full roster, both immutable records, exact prior terminal and counts, and fresh dispatch attempt lineage. Require the exact callback root grant throughout; same ledger unrelated attempts deny. Actual Pending permit and current scope are necessary for one-use dispatch authorization; arm immediately before independent Native physical submission and separately recheck authorization after Native and Transaction actual observation. Refusal is sticky; after possible effect cannot imply no-submission, abort, retry or custody release. Other owners independently verify physical and typed terminal proof; Security does not mint a receipt or promote a serving owner.
