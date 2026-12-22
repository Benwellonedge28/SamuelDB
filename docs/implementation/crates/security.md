---
document_id: "SDB-DOC-823AEA93FF389A6B555F"
title: "Implementation contract: samueldb-security"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "security"
contract_level: 2
design_path: "docs/implementation/crates/security.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","types","resource","platform","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-823AEA93FF389A6B555F-R153-01","REQ-823AEA93FF389A6B555F-R153-02","REQ-823AEA93FF389A6B555F-R166-01","REQ-823AEA93FF389A6B555F-R195-01","REQ-823AEA93FF389A6B555F-R196-01"]
test_ids: ["TEST-823AEA93FF389A6B555F-EFF5EF978D","TEST-823AEA93FF389A6B555F-R153-01","TEST-823AEA93FF389A6B555F-R153-02","TEST-823AEA93FF389A6B555F-R166-01","TEST-823AEA93FF389A6B555F-R195-01","TEST-823AEA93FF389A6B555F-R196-01"]
referenced_requirement_ids: ["F21","F22","F23","F28","F51","F53"]
prior_document_sha256: "25d273f1b83973096b80aab2b96731daf7cb59924587cd34b8d1da0f1cb8941a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1976c8fe4f8b08a17f6be97d09f85556e0b519087d02356d97753d0463fe5018"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-823AEA93FF389A6B555F-EFF5EF978D"],"dependency":["TEST-823AEA93FF389A6B555F-EFF5EF978D"],"failure":["TEST-823AEA93FF389A6B555F-EFF5EF978D"],"verification":["TEST-823AEA93FF389A6B555F-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-823AEA93FF389A6B555F-R153-01","test":"TEST-823AEA93FF389A6B555F-R153-01","status":"NotRun"},{"requirement":"REQ-823AEA93FF389A6B555F-R153-02","test":"TEST-823AEA93FF389A6B555F-R153-02","status":"NotRun"},{"requirement":"REQ-823AEA93FF389A6B555F-R166-01","test":"TEST-823AEA93FF389A6B555F-R166-01","status":"NotRun"},{"requirement":"REQ-823AEA93FF389A6B555F-R195-01","test":"TEST-823AEA93FF389A6B555F-R195-01","status":"NotRun"},{"requirement":"REQ-823AEA93FF389A6B555F-R196-01","test":"TEST-823AEA93FF389A6B555F-R196-01","status":"NotRun"}]
r195_review: {"disposition":"SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Implementation contract: samueldb-security

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope.
**Behavior:** Authenticate injected verified identities, evaluate scoped policy and provide cryptography/key ports. Never own catalog or commit.
**Allowed direct internal dependencies:** [core](core.md), [types](types.md), [resource](resource.md), [platform](platform.md), [error](error.md).
**Feature work:** [F21](../FEATURE-REGISTER.md#f21), [F22](../FEATURE-REGISTER.md#f22), [F23](../FEATURE-REGISTER.md#f23), [F28](../FEATURE-REGISTER.md#f28), [F51](../FEATURE-REGISTER.md#f51), [F53](../FEATURE-REGISTER.md#f53).
**Authority contracts:** [09-security-and-crypto-profile](../09-security-and-crypto-profile.md).

## Acceptance and failure handling
Policy epoch, denies before storage publication, and no reused crypto namespace at restart.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-security/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-security/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-security/src/principal.rs` | **principal:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/permission.rs` | **permission:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/policy.rs` | **policy:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-security/src/authorization.rs` | Verified principal, trusted action/resource and policy epoch -> deny/permit plus checked row/field obligations. | Unknown attributes deny, deny precedence, revoked/expired caller loses further batches. |
| `crates/samueldb-security/src/encryption.rs` | P1 authorized object key + immutable AAD/ordinal -> ciphertext or verified plaintext; no typed parsing first. | Bad tag/AAD, wrong scope, fresh physical key after interrupted writer. |
| `crates/samueldb-security/src/key_management.rs` | KeyCustodian commands -> scoped wrapping/rewrap claims and retired-use decisions. | Missing backup key fails readiness; no fallback prod test key. |
| `crates/samueldb-security/src/classification.rs` | **classification:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/masking.rs` | **masking:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/privacy.rs` | **privacy:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/retention.rs` | **retention:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/audit.rs` | **audit:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L10: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L1: Implementation contract: samueldb-security | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L7: literal candidate | Review context |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-823AEA93FF389A6B555F-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `types`, `resource`, `platform`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Policy epoch, denies before storage publication, and no reused crypto namespace at restart.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Policy epoch, denies before storage publication, and no reused crypto namespace at restart.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

The security crate authenticates injected verified identities and exposes scoped principal/authorization evidence and opaque cryptography/custody ports. It does not own catalog, storage mutation or transaction commit. Integrate principal binding, policy predicates and decision, publication fence and authorized owner use.

Controlling and related design paths: [principal.contract.md](../../../crates/samueldb-security/src/principal.contract.md) · [authorization.contract.md](../../../crates/samueldb-security/src/authorization.contract.md) · [policy_fence.contract.md](../../../crates/samueldb-security/src/policy_fence.contract.md) · [encryption.contract.md](../../../crates/samueldb-security/src/encryption.contract.md) · [09-security-and-crypto-profile.md](../09-security-and-crypto-profile.md).

### Normative behaviour and paired acceptance

**REQ-823AEA93FF389A6B555F-R153-01.** Security MUST enforce current subject/object/action/tenant policy at both admission and protected release; an earlier authenticated principal alone MUST NOT establish continuing authorization.

**TEST-823AEA93FF389A6B555F-R153-01 (NotRun; verifies REQ-823AEA93FF389A6B555F-R153-01).** NotRun: Authenticate tenant T, allow read of object X and stage a protected batch, then revoke the applicable policy before publication. Assert the security release fence yields zero stale bytes or existence-sensitive details, and the storage owner observes no unauthorized write.

**REQ-823AEA93FF389A6B555F-R153-02.** Security MUST NOT expose decrypted value or parse its protected typed payload before authentication of exact profile and context with approved custody evidence.

**TEST-823AEA93FF389A6B555F-R153-02 (NotRun; verifies REQ-823AEA93FF389A6B555F-R153-02).** NotRun: Verify protected P1 envelope with incorrect AAD/context under otherwise available exact key; assert typed security failure, no decoder invocation, no plaintext and key/scratch resources released. A valid envelope under correct context is a separate positive control.

### Applicability and remaining decisions

Crate boundary combines verified identity, policy, release and crypto ports. Catalog and transaction evidence remain with their owners; direct dependency ceiling remains the declared one.

**Open before D4:** Exact protection suite, qualified providers, operational activation, runtime epoch arbitration and actual Safe Rust closure need independent evidence. No profile activation or D4 claim.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [169-p1r1-key-registry-and-rotation.md](../169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](../170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../354-r052-protected-custody-evidence.md).

**REQ-823AEA93FF389A6B555F-R166-01.** Security ownership MUST require its independent qualified provider, purpose-scoped custody and current freshness. A verified ID1 lineage, historic read-only cut or provider timeout MUST NOT create protected access, writable promotion, or proof of destruction.

**TEST-823AEA93FF389A6B555F-R166-01 (NotRun; verifies REQ-823AEA93FF389A6B555F-R166-01).** NotRun: Supply complete ID1 allocation lineage and no protected freshness; refuse release. Supply isolated report of unresolved provider destruction; preserve pending status, no erasure claim.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 195 — Candidate design closure

### SEC0-FACT-PROJECTION — sterile local policy operand and projection subset, never AUTH1 activation

Grounded in AUTH1 exact typed issuer/audience generation operands, fail-closed Unknown and scoped masking before outputs. Separate local private computation on inert, test-supplied typed evidence; no actual identity verification or policy grant. Expected Basis{issuer:u64,audience:u64,policy_generation:u64,slot:u64}; observation Fact = Missing | Observed{basis,source_verified:bool,value:Unsigned(u64)|Boolean(bool)|Null|TextUnsupported}, no secret strings. Labels are fixture-only typed discriminants, not actual PrincipalContext or ID encodings. Predicate EqualUnsigned(u64)|EqualBoolean(bool) compares only exact matching value type, no coercion. Input work allowance >=1 before evaluation, zero ⇒ BudgetRefused. Missing or unverified/mismatched basis yields Unknown; exact source negative false is KnownFalse; incompatible type/null/text ⇒ TypeMismatch, not False or permit. Local predicate fact only; not full policy decision/deny precedence, no AUTH1 or current grant. Security policy owner still combines actual verified facts under selected profile; cannot fabricate source verification from test value.

Handling observation: expected Basis exact match, classification fact verified and mandatory inheritance complete, local labels Public/Internal/Confidential/Restricted with explicit allowed synthetic clearance, no production taxonomy code. Unknown label or unverified/mismatched basis/incomplete inheritance ⇒ Unknown; exact label rank > admitted fixture clearance ⇒ Ineligible; <= ⇒ CandidateEligible only, not a disclosure grant. Classification processing never relaxes a restrictive label based on field omission.

Fixed projection: two synthetic typed fields PublicValue:Absent|Null|Unsigned(u64), ProtectedValue: same. Input projection bits for two fields, one current handling observation for ProtectedValue. Only include PublicValue if explicit public projection selected; protected requires explicit selection AND CandidateEligible exact bound fact. If selected protected and ineligible/unknown, refuse all projection (no partial report or raw reason); unselected protected is Omitted without inspecting raw value. Fixed output per selected field distinguishes Omitted (not requested), Absent (selected but absent), Null, Unsigned, preserving u64::MAX and zero. No real metadata, errors or timing observations on suppressed fields. Input fixture only, local owner labels; result is private fixture observation not actual public data release. No external grant, enforcement, audit, crypto, other policy grammar, identity lookup, I/O, allocation, global state or new Error code. Synchronous fixed scalars, no wire/serialization or persistence. Actual policy conjunction, authorization, sensitive query/metadata projection and release gate remain held.


 Proposed isolated default-off sec0-fact-projection feature. Exact selected existing source roles: policy_expression.rs, classification.rs, masking.rs, lib.rs. Exact dependency graph: zero normal/dev/build dependencies. No extra targets, new paths, external packages, codegen or implicit default/all-features union. Existing native x86_64-unknown-linux-gnu host/target, edition2021 resolver2 and proposed Rust/Cargo 1.97.1 basis; actual toolchain/source/manifest/lock/unit graph/P-SAFE and same-source tests NotRun. This documents a candidate scope only; no existing scope or build activation changed.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-security/Cargo.toml.contract.md) · [172-auth1-permission-and-policy-decision.md](../172-auth1-permission-and-policy-decision.md) · [173-auth1-row-field-and-plan-obligations.md](../173-auth1-row-field-and-plan-obligations.md) · [09-security-and-crypto-profile.md](../09-security-and-crypto-profile.md) · [policy_expression.contract.md](../../../crates/samueldb-security/src/policy_expression.contract.md) · [classification.contract.md](../../../crates/samueldb-security/src/classification.contract.md) · [masking.contract.md](../../../crates/samueldb-security/src/masking.contract.md) · [lib.contract.md](../../../crates/samueldb-security/src/lib.contract.md).

**REQ-823AEA93FF389A6B555F-R195-01.** Exact SEC0-FACT-PROJECTION selected boundary MUST preserve its typed result authority and scope-defined validation, ordering and refusals without importing live capability.

**TEST-823AEA93FF389A6B555F-R195-01 (NotRun; verifies REQ-823AEA93FF389A6B555F-R195-01).** FACT-PROJECTION-OWNER: known exact equal fixture yields KnownTrue but no Permit; stale claim Unknown, classification incomplete and both-field protected request refuse whole projection. Null and zero preserved only selected eligible. NotRun.

**Design handoff disposition:** SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

### SEC1-LOCAL-CUSTODY — exact private policy/fence, derivative and receipt metadata reducer

Selected reusable authority-input reducers and one exclusive volatile publication metadata state, not AUTH1 live policy installation or protected/user release. Producer-supplied immutable observed owner facts are typed evidence for planning; successful proposal never substitutes current enforcement. Basis {instance:u128, tenant:u128, generation:u64, principal:u128, scope:u128, purpose:u64, recipient:u128, resource:u128, version:u64, cut:u64}; required IDs nonzero, opaque typed integer model labels not durable format. Exact full tuple equality; no derived hash/provenance. VerifiedFact = Unknown | Observed{basis, eligible:bool}; only matching positive observed fact eligible for corresponding operation; mismatched/stale classified separately from absence or negative. This fixture does not authenticate or issue actual principal. Actual authoritative producer remains separately qualified; owner identity input must not trust caller display values. Private outward result local typed disposition not public grant, record, crypto/auth error code, route or serialized token.

Policy admin planner: input current expected PolicyRecord{tenant,revision:u64,digest:[u8;32]}, candidate exact new digest/revision, independently observed current predecessor approval fact bound to same scope, observed current policy. Exact predecessor must compare equal, candidate revision checked predecessor+1 and digest can equal only if distinct explicit intended revision, no auto-rebase; approval from candidate generation never qualifies. Proposed next record only; actual owner durable CAS independently validates state and original attempt receipt, no active installation here.

Fence: exclusive private local state {instance,tenant,generation:u64, closed flag, last_transfer_sequence:u64}, initialized from admitted fixture incarnation/tenant and no transfer. Private proposal binds original full Basis, nonzero intent and next sequence, local prepared envelope metadata (opaque u128, no data bytes), expected state generation and observed release fact. Output gate takes moved proposal, &mut local state, current observed identical scoped release fact, cancellation bool. Compare exact state/basis and expected next sequence, no closed/revoked/canceled; checked next-sequence increment before mutation; generation changes only on revocation. On success record transfer sequence once and return owned private TransferObservation (intent, scope, sequence, envelope metadata). No network, actual recipient delivery or payload; records observed admission only. Fence/revoke(&mut) increments generation checked and closes/invalidates all previously prepared proposals; no wrap, on exhaustion state closes without new transfers. Transfer-first old observation remains historical; fence-first denies new transfer. Duplicate moved or differently created same sequence cannot replay; state exclusive no callbacks or external protocol pending. Actual authorization publication under qualified owner guard outside this cell.

Privacy reducer checks exact derivative source basis, independent source policy and recipient purpose/projection evidence, all complete and matching; any explicit negative/mismatch dominates missing/unknown, otherwise missing/unknown yields unresolved; return private candidate eligibility or unknown/deny. Projection is typed opaque projection_id:u128 and observed allowed projection id, no raw records; missing fields or changed recipient denied; no DP/math, real release or public scope. Share planner uses exact version, source policy generation, batch ordinal and independent current facts. ShareState contains expected basis and next_batch u64; plan checks expected ordinal, known eligible source and recipient; local metadata AdvanceBatch consumes exact matched private transfer observation for same basis+intent+envelope AND exact expected ordinal and transfer sequence (sequence pinned by preparation), not inferred from delivery. Proposal holds immutable expected next batch and full transfer metadata; require current positive exact facts again before advancement; non-copy observation constructed only by local fence, not by raw caller scalar. Checked next_batch increment; no reuse, revoke changes scope generation so further batches refuse. Actual recipient transport/irreversible release remains separate.

Retention planner: observed exact current basis, explicit action Inspect|ProposeDispose, current action authorization, holds Known(bool)/Unknown, complete copy graph/reference/pin evidence flags. Inspect returns non-destructive observed state; ProposeDispose only if independent action auth exact positive, current hold=false, closure complete and no live refs/pins observed; unknown remains unresolved. Return private disposal proposal bound to exact immutable locator/version/generation, not a claim, tombstone, key destruction or erased data. Actual durable withdrawal fence and provider outcome remain owner.

Audit reducer: caller-provided fixed mutable slots for private append metadata, count used initialized zero, all slots initialized None, exact instance/tenant; private owner never accepts a caller-forged used count or permits caller mutation while borrowed; each record {operation:u128, event kind Intent|Outcome, basis, outcome Unknown|Committed|Aborted|Denied, observed_owner_receipt:Option<u128>} only owner-issued receipt observation for known committed/aborted terminal (required); Intent requires Unknown/no receipt, Outcome Unknown no receipt or explicit unresolved; Denied no effect receipt required. Check tuple/basis and known receipt shape; scan used prefix, same operation+kind exact record ⇒ AlreadyRecorded index; same key different record ⇒ Conflict (Unknown Outcome may NOT overwrite later; prospective terminal entry must be distinct later revision in future scope; for this profile only one Intent plus one proven terminal Outcome, do not append Unknown outcome as terminal). Unknown observation returns Pending without append; if Intent absent, Outcome requires matching Intent basis before append. Exact record identity independent of names/digests. Capacity from caller fixed slice and explicit work grant; no overwrite/eviction; safe checked index/state update, no mutation on any failure. Return metadata observation only, not signed or durable audit proof. All selected functions bounded scalar or explicitly charged slice scans, no heap, callbacks, logs, file/network, crypto, ambient time, or data values. Errors remain scoped local typed categories (Mismatch, Unavailable, Denied, Stale, Exhausted, Invalid, Conflict/Pending). Private design inputs cannot serve as actual external verification.


Separate explicit default-off sec1-local-custody design-only cell. Select exactly existing source positions policy_admin.rs, policy_fence.rs, privacy.rs, share_grant.rs, retention.rs, audit.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.


### KEY0-METADATA — independently selected protected custody intent and rotation-plan state

Private logical planners only; no selected cryptographic primitive, wrapping operation, real key, plaintext, encrypted bytes, provider connection or live custody grant. KeyRef metadata exact {store:u128, scope:u128, domain:u128, provider:u128, immutable_key_id:u128, version:u64}; nonzero identity IDs; version nonzero. Metadata identity supplied by authoritative producer, not verified by planner, and not mutable alias, no actual wire/durable encoding. KeyRecord {KeyRef,state:Pending|ActiveWrite|ReadOnly|Retired|Destroyed|DestroyPending, authority_generation:u64, write_epoch:u64, quarantine:bool}. Two-record ActivatePlan inputs exact expected current authority generation, exactly one active predecessor and one matching-domain distinct Pending successor with current independent qualification/approval observed; compare both observations generation and write_epoch, reject quarantined versions, same immutable ID/version, mismatched domain or missing proof; checked generation+1 and write_epoch+1. Return immutable plan marking predecessor ReadOnly and successor ActiveWrite atomically with same successor gen/epoch; do not publish individually. No actual registry mutation. RetirePlan requires exact observed current generation, ReadOnly unquarantined key and closed dependency proof from all seven classes: live objects, snapshots, checkpoint stages, restores, archives, process leases, holds. Each class CompleteZero|Present|Unknown. Any Present ⇒ DependenciesOpen; else any Unknown ⇒ Unresolved; only all CompleteZero ⇒ proposal to Retired at checked next authority generation, not provider destruction. DestroyPending/Destroyed are only observed metadata states in this scope: no destructive transition proposal. Actual lease/retirement guard and durable registry CAS remain outside.

Custody intent resolver input exact Intent {operation:u128, KeyRef, purpose:Verify|Wrap|Unwrap|Rewrap, object:u128, context:[u8;32], expected_authority:u64, expected_write_epoch:u64}; context opaque owner supplied canonical digest, no algorithms or protection claim, no private key. Current admitted KeyRecord matched exactly; quarantine/retired/destroyed/pending/unknown state refuses new use; ActiveWrite may prepare any named purpose only with independently observed positive current grant for exact full intent; ReadOnly only Verify/Unwrap/Rewrap with same exact current purpose fact; no new Wrap. Scope-appropriate use depends on actual provider/security owner, so output is metadata proposal only. Prior operation evidence lookup provided as Missing | Pending(exact intent) | Known(exact intent, scoped receipt_ref:u128) | Unavailable; compare original complete intent even if display alias changed. Same operation+different intent conflict. Pending or Unavailable => ResolveOriginal/Unresolved no new proposal; Known same => already observed receipt reference subject to independent current disclosure fact, no renewed grant; Missing may prepare intent if current eligibility permits. Exact known receipt historical not itself capability. No new provider call, retry, custody lease, unwrap or raw material. Input scalars fixed; checked counters, no heap/IO/callback/digest/clock; typed local observations/proposals. Actual current authenticated key usage, protected write, physical rotation, destruction and wrapper format remain separately held. Select exact lib/key_management/key_registry only under separate default-off key0-metadata, no package edges externally, no encryption module. Native previous target/toolchain qualification, no source/build/runtime change.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-security/Cargo.toml.contract.md) · [policy_admin.contract.md](../../../crates/samueldb-security/src/policy_admin.contract.md) · [policy_fence.contract.md](../../../crates/samueldb-security/src/policy_fence.contract.md) · [privacy.contract.md](../../../crates/samueldb-security/src/privacy.contract.md) · [share_grant.contract.md](../../../crates/samueldb-security/src/share_grant.contract.md) · [retention.contract.md](../../../crates/samueldb-security/src/retention.contract.md) · [audit.contract.md](../../../crates/samueldb-security/src/audit.contract.md) · [lib.contract.md](../../../crates/samueldb-security/src/lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../286-p048-signed-audit-records.md) · [key_management.contract.md](../../../crates/samueldb-security/src/key_management.contract.md) · [key_registry.contract.md](../../../crates/samueldb-security/src/key_registry.contract.md) · [169-p1r1-key-registry-and-rotation.md](../169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../354-r052-protected-custody-evidence.md) · [170-p1r1-authority-backup-and-restore.md](../170-p1r1-authority-backup-and-restore.md).

**REQ-823AEA93FF389A6B555F-R196-01.** SEC1-LOCAL-CUSTODY owner MUST preserve exact private owner-input/output semantics and scope specified here; no effect authority inferred. KEY0 metadata planning separately MUST not mint or use any key and requires exact rotation/closure/intent evidence.

**TEST-823AEA93FF389A6B555F-R196-01 (NotRun; verifies REQ-823AEA93FF389A6B555F-R196-01).** SEC1-OWNER: predecessor proposal and metadata transfer/revoke schedules, derivative second batch refuses changed scope, disposal candidate no erase and duplicate audit unchanged. KEY0-OWNER: positive pending→active plan with exact predecessor becoming ReadOnly, unknown archive dependency refuses retire, original pending custody remains unresolved without provider call.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
