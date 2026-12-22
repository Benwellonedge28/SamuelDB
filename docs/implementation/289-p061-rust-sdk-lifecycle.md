---
document_id: "SDB-DOC-4D2E4A2B8FEA4485DB19"
title: "P061 · Rust SDK lifecycle and concurrency (RSDK-LIFE1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/289-p061-rust-sdk-lifecycle"
contract_level: 3
design_path: "docs/implementation/289-p061-rust-sdk-lifecycle.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4D2E4A2B8FEA4485DB19-R197-01"]
test_ids: ["TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6","TEST-4D2E4A2B8FEA4485DB19-R197-01"]
referenced_requirement_ids: ["F25","P061"]
prior_document_sha256: "6b486f354fcf3f2e79c155c07259b5db549faceaa38b385edcb21665d542b622"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "265972aba33001ab9a98ecb0725d9b1918732d2762c757eda48db4213834bd23"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6"],"verification":["TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6"]}}
paired_requirement_tests: [{"requirement":"REQ-4D2E4A2B8FEA4485DB19-R197-01","test":"TEST-4D2E4A2B8FEA4485DB19-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim."}
---

# P061 · Rust SDK lifecycle and concurrency (RSDK-LIFE1)

**Revision 054:** [Scoped design refinement](368-r054-first-server-handoff.md); applies only to the named candidate profiles.

**Revision 046 refinement:** [Exact scoped decision](310-client-stream-and-telemetry-reconciliation.md). Where this applies, it takes precedence over the prior candidate wording; all unspecified profiles remain separate.

**Revision 045 · candidate design, not an implementation.** [F25](features/F25.md) · [Existing owner contract](../../crates/samueldb-client/src/client.contract.md).

## Scope, authority and contract

Database/session handles may be shared only for concurrent transports. Transaction handles require mutable ownership to enqueue statements and commit consumes the transaction. Key pools by authenticated scope, security configuration and negotiated capability digest; don't reuse cross-principal state. Streams own credit and snapshot leases; explicit close waits for bounded cleanup, while Drop only schedules best-effort cancellation, never blocking I/O. Session close fences new admission before draining or canceling existing streams. Cancellation after commit submission may mean an unknown outcome; query the existing durable receipt scoped to the original identity and digest. Reconnect renegotiates under the same required capabilities; never weaken or replay a mutation automatically.

## Acceptance evidence

Fixture: session close races two streams and a submitted commit, drops both leases, rejects later admission and resolves the existing commit without duplication.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Scope, authority and contract | Review section |
| Ownership | L9: Scope, authority and contract | Review section |
| Does not own | L9: Scope, authority and contract | Review section |
| Requirements | L11: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: P061 · Rust SDK lifecycle and concurrency (RSDK-LIFE1) | Review section |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L11: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: Database/session handles may be shared only for concurrent transports. Transaction handles require mutable ownership to enqueue statements and commit consumes the transaction. Key pools by authenticated scope, security configuration and negotiated capability digest; don't reuse cross-principal state. Streams own credit and snapshot leases; explicit close waits for bounded cleanup, while Drop only schedules best-effort cancellation, never blocking I/O. Session close fences new admission before dr […]; existing IDs TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Fixture: session close races two streams and a submitted commit, drops both leases, rejects later admission and resolves the existing commit without duplication.; existing IDs TEST-4D2E4A2B8FEA4485DB19-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 197 — Candidate design closure

### RSDK-LOCAL1: true local typed Rust SDK wrapper and compatibility verification cell
The existing SDK may support embedded and negotiated remote clients independently, but this first selected local facet uses only real native G1-V Core public typed handle wrappers. No W1 auth, Session, transport request ID, network, server, pool, implicit storage open, callback, async or durable outcome key available. Positive scope has real owner types and actual lifecycle, not Rust SDK facade with hardcoded responses. Host creates its actual qualified EnginePort adapter over real memory provider using approved G1-V owner composition seam; SDK cannot create a qualified port, provider proof, local identity or permit, and never imports concrete transaction/store implementation. Existing qualified explicit synthetic local profile only.
Proposed exact Rust responsibility signatures (abstract design labels): LocalDb<'h,P:Core::EnginePort> owns moved opaque Core::DatabaseHandle<'h,P>. OpenLocal(ValidatedOpenContext, QualifiedPort<'h,P>, owned RequestGrant) calls existing explicit Core OpenVolatile, returning LocalDb + owner EffectiveProfile and SnapshotStamp or original G1vError. Alternatively WrapLocal takes moved already owner-admitted DatabaseHandle, no raw identity/permit or caller-set ready flag; wrapper cannot reopen or duplicate instance. Store and pass associated owner types, never clone private token, convert values to float, reshape Decimal/Rational or serialize as JSON. LocalRead<'db,'h,P> borrows LocalDb and owns original Core ReadTxn; LocalWrite owns original Core WriteTxn under mutable ownership. BeginRead(&LocalDb, ReadMode, owned grant) and BeginWrite(&LocalDb, owned grant) invoke Core unchanged, return wrappers with same lifetime/authority. Read(&LocalRead, P::ReadRequest, owned grant) returns exact P::ReadResult; write(&mut LocalWrite, P::WriteRequest, grant) invokes exact owner capability, not second storage or model. No SDK authority beyond Core/EnginePort. End consumes LocalRead and explicitly delegates owner cleanup; Commit consumes LocalWrite, returns P::VolatileCommit or original typed failure, with internal owner obligations maintained on failure; Abort consumes wrapper through exact owner API. No durable receipt or replay entry exists. Public Close(&LocalDb, Deadline) delegates Core fence immediately and retains original handle for cleanup-only continuation on DrainIncomplete; no new open or false success after unresolved cleanup. Drop invokes existing bounded no-panic Core fallback only; no hidden I/O, blocking transport or new allocation. Owned result remains original owner storage/charge and can outlive read only where genuine owner result allows it; caller releases exactly once. No invented wrapper for values, No unsafe code, no raw token extraction/Any/downcast.
SDK exact normal graph and separate compatibility target defined below. Compatibility verification compares actual native Core vs local wrapper route, not displays or two fabricated results. Host creates two independently admitted private G1-V stores using same transaction-owned adapter type. Each independently creates typed KV (Integer→Integer) in own Write, Put key7=9007199254740993 in separate Write, commits local frontiers 1 and 2. Native route Core Get and SDK route exact same Model-owned typed Get request, actual Found of exact Integer >2^53, independent absent key8 yields NotFound. Independently compare canonical typed value against numeric owner exact integer expected, not string equality. Reuse same scoped owner grants structure but separate real instances; no forwarding opaque ID from A to B. For SDK wrapper mutation commit/error, assert same owner CommittedVolatile frontier and no durable outcome. Verify older wrappers/foreign tokens rejected or unavailable, second writer Busy with first still active, cancellation/denied scope before output observed separately, release original read/write/result and close successfully. Error or cleanup interruption never turns unknown effect into successful retry or fallback. All exact public owner APIs and selected graph tests NotRun.
New independent proposed package name samueldb-sdk-rust, library target samueldb_sdk_rust existing sdks/rust/src/lib.rs, local-only selector rsdk-local1 default off; direct normal edges only samueldb-core/g1-v and samueldb-error/g1-v defaults off. Core transitive Resource and Registry, Registry→Resource/Error, Resource→Error, Error→none. No direct concrete provider/transaction/storage/Model/Types or Client/Protocol packages in SDK normal closure. Exact selected normal SDK facet roles: 11 Core+7 Registry+8 Resource+7 Error=33 plus SDK lib=34. Actual host must independently select public concrete G1-V owner adapter. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
Separate explicit sdk_compatibility integration target declared once in sdks/rust/Cargo.toml: ../../tests/integration/sdk_compatibility.rs, required rsdk-local1 and distinct sdk-local-verify selection; normal SDK graph unchanged, exact dev-only host owner edges registry, resource, transaction, storage-memory, types, numeric, model, schema, security all g1-v defaults off (Core/Error already normal). Do not put provider/testkit normal SDK edge; no Testkit dependency needed; dev host reaches same complete 135 G1-V normal companion roles, plus SDK lib, test source =137 selected role paths. No external/build/proc macro or extra test target; no all-features. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [lib.contract.md](../../sdks/rust/src/lib.contract.md) · [sdk_compatibility.contract.md](../../tests/integration/sdk_compatibility.contract.md) · [Cargo.toml.contract.md](../../sdks/rust/Cargo.toml.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [lib.contract.md](../../crates/samueldb-core/src/lib.contract.md) · [model.contract.md](../../crates/samueldb-model/src/model.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [client.md](crates/client.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-4D2E4A2B8FEA4485DB19-R197-01.** Native Rust SDK MUST preserve public Core/Transaction owner typed carrier identity, real lifecycle and resource custody without parallel storage, transport or false durable outcomes.

**TEST-4D2E4A2B8FEA4485DB19-R197-01 (NotRun; verifies REQ-4D2E4A2B8FEA4485DB19-R197-01).** SK-01–06 actual native/local SDK typed parity, absence, scope, mutation receipt/Busy, cleanup/close and selected graph; no runtime tests run.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
