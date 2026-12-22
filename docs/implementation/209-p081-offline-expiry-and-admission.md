---
document_id: "SDB-DOC-94F0F79009FB01AA37B1"
title: "P081: offline grant expiry and admission"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/209-p081-offline-expiry-and-admission"
contract_level: 3
design_path: "docs/implementation/209-p081-offline-expiry-and-admission.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-94F0F79009FB01AA37B1-R197-01"]
test_ids: ["TEST-94F0F79009FB01AA37B1-R197-01"]
referenced_requirement_ids: ["P081"]
prior_document_sha256: "9fcaec13be29c1ea3fa01f492a04e90797f4a9f3cd4cc5ed3b5da7da7cbf329f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ddf340e0f33b9f58e055da4463009c12d62fd311e64e8734b3ee76cc2afd0a5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-94F0F79009FB01AA37B1-R197-01","test":"TEST-94F0F79009FB01AA37B1-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission."}
---

# P081: offline grant expiry and admission

**OFF1 refinement, not live authority while disconnected.** Canonical signed grant binds tenant/device/nonreused incarnation, operation/resource whitelist, policy/schema epochs, trusted issuer/verifier, unique grant ID, validity interval and cumulative limits for operations/bytes/work. Verify against independent enrollment trust, not label, local wall clock or user-provided key. Store signed grant and admitted cumulative usage in qualified local durable state, including anti-rollback evidence. Re-enrollment cannot recreate unused spend from an earlier incarnation.

At online enrollment, admit bounded issuer-time anchor [lo,hi], monotonic reading and continuity identity. At authoring time combine elapsed-time lower/upper bounds and uncertainty conservatively: true time is in [lo+minElapsed, hi+maxElapsed], accounting for admitted drift. New operation requires that entire closed time bound lies inside signed half-open [notBefore,expiry), including strict upper < expiry. Invalid continuity, rollback/reset, clock suspension without known elapsed bound, ambiguity after restart, arithmetic error or stale consumption state refuses until new trusted online evidence. Do not treat device monotonic time alone as trusted anti-rollback. A clock or provider that cannot justify continuity cannot offer this mode; normal wall time cannot extend an expired grant.

Admission writes provisional change and grant charge under one fenced local transaction. Same exact scoped request returns existing disposition without new spend; changed digest refuses. Must reconcile unknown local commit against original decision before additional spend is authorized. Pending operations remain pending after expiry/reset; do not erase, renew, commit remotely or retroactively accept them. Destination authenticates new session and checks current scope/grants and expectation at authoritative decision, independent of offline admission.

Acceptance: upper bound equal to expiry refuses, exact in-window conservative interval admits. Wall rollback, unproved reboot and restoring old quota evidence refuse new work without deleting pending. Replay after lost local acknowledgment charges once. Device-side valid grant with destination-side revocation cannot authorize new authoritative effect.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L5: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L3: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | L3: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
| Traceability | L3: literal candidate | Review context |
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


## Revision 197 — Candidate design closure

### OFF1-EXPIRY0: independently testable exact offline expiry and spend fixture
This reference has concrete behavior as a pure owner-side scalar transition model, independent of earlier OFF1-SETTLE0 group/union scope. It accepts fixed-size by-value signed-grant-shaped synthetic descriptors; no real signature proof or authority, no volatile substitute for a durable spend. Exact fixture identity fields: tenant, device, grant IDs [16], incarnation u64, policy/schema epoch u64, operation class opaque u8, original operation key [16] and digest D32. Descriptor includes half-open validity [notBefore,expiry) u64, anchor [lo,hi] u64 inclusive and monotone elapsed [min,max] u64 inclusive, continuity identity D32, current observed continuity binding and explicit validated synthetic grant/clock/spend-state markers. Counters operations/bytes/work each unsigned u64 limit and current admitted usage; new request costs one operation and specified nonnegative byte/work costs. Retain prior recorded disposition for original exact scoped operation and any unresolved previous spend. This is one-record fixture, not a universal dedupe journal. Record state prior=Absent/Unknown(original)/Known(original,usage_after); value is fixture metadata, not authenticated receipt.
Pure function EvaluateNewSpend consumes immutable fixture state and proposed same-scope operation: first exact scope, grant, epochs, class, current synthetic authorization and identity checks; foreign/mismatched grants refuse without time check or pending-state disclosure. Same known original key+digest under current disclosure marker returns Existing unchanged; changed digest for same key Conflict unchanged; original unknown or any unresolved previous spend => HoldOriginal, no additional spend. For genuinely new candidate check positive synthetic qualified issuer/continuity/spend markers and exact continuity identity; restore old usage, reboot without continuity or changed incarnation refuse regardless displayed wall time. Validate notBefore<expiry, lo≤hi, min≤max and current monotonic anchor validity marker, usage≤limit each dimension. Compute low=lo+min and upper=hi+max with checked u64 additions; failure invalid/refuse, never saturate; admit entire closed interval iff low≥notBefore and upper<expiry. Equality upper=expiry refuses. Checked simultaneous new usage ops+1, bytes+cost, work+cost; any overflow or >cap refuses unchanged, no cross-dimension borrowing. Return Candidate with full expected usage vector and immutable original operation identity, no externally effective operation. A separately supplied synthetic complete local atomic spend-and-provisional-write marker matching exact original operation and candidate before/after usage may return fixture Known new state; ambiguous marker leaves original Unknown and prohibits next spend; matching duplicate no second usage delta. No new key, operation authorization, destination effect or durable proof. Actual signed encoding, verifier, anti-rollback store, local transaction and continuity provider remain required in OFF1, not supplied here. All transitions by-value fixed O(1), no heap or external state, no test clock access.
Separate off1-expiry0-reference default-off selector on existing samueldb-sync library; selects only lib.rs and offline.rs, zero direct normal/dev/build/external/proc-macro dependencies. Fixed-size scalar fixture model, no host provider, crypto, durable store or unbounded list. Exact integration test target offline_grant_expiry at ../../tests/fault/offline_grant_expiry.rs relative to crates/samueldb-sync, required off1-expiry0-reference; no other test targets or auto-discovery, actual selected role count three. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
OE0-01 validity [100,120), anchor[104,105], elapsed[8,14] gives [112,119], candidate usage (1,4,7); separate exact matching commit marker records Known(usage1,4,7). Elapsed[8,15] gives [112,120] refusal. Replay same known exact key after expiry under valid current disclosure returns Existing unchanged, cannot authorize new spend. OE0-02 same key changed digest Conflict; Unknown prior prevents new spends K2 even within valid interval, same original resolution only. OE0-03 limits operations2,bytes10,work20, initial usage(1,9,19), costs(1,2,1): bytes exceeds cap, no changes to any dimension. u64::MAX +1 fails checked; lo or hi addition overflowing refuses. OE0-04 changed continuity or rollback marker false, restored stale spend marker false, different device incarnation: unchanged provisional/Unknown; no new privilege. OE0-05 positive valid local marker cannot imply destination acceptance; no real provider/auth/signature/ledger invoked. These fixtures exercise actual selected Sync reference function via explicit test target; independent expected arithmetic and state, not a second implementation in test. All Rust tests NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [offline_grant_expiry.contract.md](../../tests/fault/offline_grant_expiry.contract.md) · [sync.md](crates/sync.md) · [Cargo.toml.contract.md](../../crates/samueldb-sync/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-sync/src/lib.contract.md) · [offline.contract.md](../../crates/samueldb-sync/src/offline.contract.md) · [200-offline-provisional-batches.md](200-offline-provisional-batches.md).

**REQ-94F0F79009FB01AA37B1-R197-01.** Offline expiry reference MUST enforce complete conservative time interval, checked simultaneous usage and original identity recovery without claiming actual signed/durable authority.

**TEST-94F0F79009FB01AA37B1-R197-01 (NotRun; verifies REQ-94F0F79009FB01AA37B1-R197-01).** OE0-01–05 independently compare [112,119] admitted candidate vs strict [112,120] refusal, overflow, continuity and same-operation fixture spend; actual tests NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the independent OFF1-EXPIRY0 scalar reference and exact existing fault test target. Actual signed grant verification, persistent anti-rollback/spend and reconnect authority remain held, no real offline admission..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
