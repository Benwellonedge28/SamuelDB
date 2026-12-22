---
document_id: "SDB-DOC-0B9FFC3A78E159910166"
title: "Fourth implementation handoff: one standalone server and exact client"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/368-r054-first-server-handoff"
contract_level: 3
design_path: "docs/implementation/368-r054-first-server-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-0B9FFC3A78E159910166-R196-01"]
test_ids: ["TEST-0B9FFC3A78E159910166-R196-01"]
referenced_requirement_ids: ["F01","F21","F23","F24","F25","F26","F56"]
prior_document_sha256: "cbbda47016a3efb1c4f5b1998157d95151ccd44bfbaa59ea3c5bf6e5e665a03d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "467bd2bfa1af1920ac1d6a059d19d44cd2212c3c5e24c01ef9d3e73390037b00"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-0B9FFC3A78E159910166-R196-01","test":"TEST-0B9FFC3A78E159910166-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun."}
---

# Fourth implementation handoff: one standalone server and exact client

**Revision 078:** [Server shutdown ownership](../../crates/samueldb-server/src/shutdown.contract.md) preserves the distinction between draining and terminal effects.

**Revision 058:** [Scoped design refinement](395-r058-offline-cdc-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 056:** [Scoped design refinement](380-r056-single-group-replication-handoff.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](374-r055-recovery-and-movement-handoff.md); applies only to the named candidate profiles.

**Revision 054 candidate · F01/F21/F23/F24/F25/F26/F56.** Continues the [read pipeline](361-r053-query-implementation-handoff.md) and [local durability](355-r052-durable-implementation-handoff.md). Begin with independently qualified in-memory transport semantics and synthetic principals. This is a handoff, not server code, a runtime qualification, or a permission to deploy.

| Order | Existing source seams | First observable exit |
|---|---|---|
| Configure and assemble | [Builder](../../crates/samueldb-core/src/database_builder.contract.md), [server](../../crates/samueldb-server/src/server.contract.md), [listener](../../crates/samueldb-server/src/listener.contract.md) | Validate whole policy/provider/profile before publication, freeze generation and effective limits, prepare endpoints privately, keep application gate closed until qualified Ready. |
| Establish scoped session | [Handshake](../../crates/samueldb-protocol/src/handshake.contract.md), [session manager](../../crates/samueldb-server/src/session_manager.contract.md), [connection](../../crates/samueldb-server/src/connection.contract.md) | Hello/Chosen and bounded authentication are separate from application dispatch; a stale verifier cannot bind a reused slot; no implicit plaintext downgrade. |
| Exact request and response | [Framing](../../crates/samueldb-protocol/src/framing.contract.md), [request](../../crates/samueldb-server/src/request.contract.md), [client](../../crates/samueldb-client/src/client.contract.md) | Apply versioned frame bounds then authorize typed operation. For the initial gate use an authorized typed read. Regulate output credits and preserve terminal outcome/incomplete distinction; register writes separately with their receipt/cancellation tests. |
| Reconnect and stop | [Client pool](../../crates/samueldb-client/src/pool.contract.md), [shutdown](../../crates/samueldb-server/src/shutdown.contract.md), [W1 qualification](187-w1-independent-qualification.md) | New connection renegotiates and reauthenticates; closed generation cannot authorize retry. Shutdown closes new admission, drains safe work, preserves durable unresolved scopes and releases local resources without manufacturing an abort. |

## Qualification boundaries

1. Fragmented ordered bytes and synthetic peer evidence should produce identical results to unfragmented input; malformed or unauthorized states dispatch zero operations. Bind one approved version and peer before first request.
2. Disconnect under zero data credit, during reads, and just before/after transport takes ownership of an admitted mutation when testing qualified write paths. Independently compare authority state and client's last visible outcome. Detached operation cannot be resubmitted as new merely due to a timeout.
3. Verify graceful close under blocked reader, queued frames and an unresolved write. Existing local synthetic transport qualifications do not prove a real listener, actual TLS credential binding, host Safe Rust dependency closure, deployment or protected data readiness.
4. Advertise only named supported capability tuples. REST/other clients, remote TLS, multi-tenant production, alternate stores and bulk mutation have independent admission and verification contracts. Do not open a public listener to compensate for missing synthetic/runtime evidence.

No new planned Rust source path is introduced here; later source remains bound to exact sibling contracts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L23: literal candidate | Review context |
| Does not own | L23: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L24: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Fourth implementation handoff: one standalone server and exact client | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: Fourth implementation handoff: one standalone server and exact client | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L24: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L22: literal candidate | Review context |
| Observability | L22: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L22: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–20, Fourth implementation handoff: one standalone server and exact client; L14: &#124; Order &#124; Existing source seams &#124; First observable exit &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

### SERVER-LOCAL1 actual bounded service composition candidate
The earlier first-network server profile remains held behind exact qualified W1 adapter/credential and complete typed request/result registry. Instead an explicitly separate, useful in-process local service application target exercises actual G1-V owner APIs and actual server-owned readiness/admission/drain logic. It is not an embedded fallback when W1 is unavailable, not a publicly reachable endpoint, not deployment, not a mock or a second engine: the selected executable assembles the real transaction-owned VolatileAdapter on the approved memory provider through Core and drives one genuine typed Get through the selected Server synchronous service. Use the local existing G1-V synthetic host principal contract with actual security evaluation and admitted Resource grants, not fake boolean authority, not credentials supplied by CLI or environment. No socket/IPC/TLS/read of on-disk data root/fallback, no transport or fake network descriptor. Actual result comes from committed owner state, not precomputed constant. This is a narrow local reference composition to validate production owner seams; future true standalone protected server remains a separate contract.
**Invocation:** selected explicit app binary with exactly one literal argument --local-reference; any other args or profile request refuses before factory invocation. No ambient credentials/env data root; only fixed local synthetic tenant/main, explicit finite fixture config/limits, qualified G1-V profile and fresh in-process instance. Compile selector off yields no selected binary target, not operational startup. App owns host adapter/provider lifetime and fixture input; Server owns synchronous service gate and moved opaque DatabaseHandle. The one local fixture operation sequence is bounded by declared owner grants (no arbitrary semantic limits); no concurrent service threads or queue. No actual startup in this revision.
**Positive startup and bootstrap:** select original approved G1-V memory registry and Resource grant via same public host adapter pattern as existing embedded target (no copy of engine logic). Obtain actual coherent genesis frontier/catalog=0, one fresh owner-incarnation handle; unpublished until all mandatory bootstrap evidence. Under fixed exact synthetic schema create KV named service_fixture with nonnullable Integer keys, nonnullable Integer values; schema create own Write at expected epoch0, CommitWrite must return genuine CommittedVolatile frontier1/catalog1. Then actual Put key7,value 9007199254740993 in separate Write, CommitWrite genuine frontier2/catalog1. End/drain each writer per owner rules, no private memory access. On any failure abort unpublished overlay only when owner authorizes; known commit remains known until local instance closes, never claim durable. Never mark local Ready on partially completed bootstrap, unresolved custody, missing actual observed stamp or denied owner operation.
**Server owner interface (abstract signatures, not current Rust ABI):** LocalService<'h,P:Core EnginePort> owns an Option<DatabaseHandle<'h,P>> and private single-caller state Constructing/ReadyLocal/Draining/Closed/NeedsRecovery, nonreused local service generation and one active call marker. StartLocal consumes moved admitted handle plus one current owner-issued startup read grant; Server invokes actual Core BeginRead(snapshot) and explicit End on the same handle as readiness probe, requiring both successful. App independently verifies its original two bootstrap CommittedVolatile observations (not an input boolean or proof minted by Server); no raw frontier assertion grants readiness. If a public Core snapshot-stamp observation is available, use actual observed stamp without private token access; otherwise preserve the known original two volatile commit stamps and actual owner read outcomes rather than inferring stamp from result. Bound startup to exactly one probe, one CreateKV, one Put, two service Get and one close sequence, no loops/retries. Reject incompatible profile or stale/closed handle, no Ready bool derived from caller input alone; bind exact live instance generation. Actual library exposes no listener/connection/session constructor under this selector.
ReadLocal(&mut LocalService, P::ReadRequest, owned exact admitted begin/read grants) -> P::ReadResult or G1vError uses Core BeginRead over its owned current handle, snapshot mode, original scope; dispatch existing owner-defined typed Get carrier through actual Core read and adapter, receive actual model-owned Found/NotFound result, then explicit End of that same pinned read. Call grants remain original owner-issued, no server widening or duplicate reservation. The Server route gate admits one synchronous call under current ReadyLocal; Rust exclusive mutable borrow and private state fence prevent concurrent close/admission. No callbacks under private gate; no caller-forged permit, raw object handle, (id,bool) proof, byte coercion or separate data owner. Do not return a successful read if End/cleanup uncertain; retain owner custody/quarantine, needs recovery. On success result stays owned/charged and is returned only under Core's already-authorized release semantics plus explicit End. The internal service gate is not a public validation of associated request subtype; only the selected app constructs the two actual Get requests. Existing Core owner request semantics are unchanged; no new Get-only public API or Scan admission claim is made. App submits typed Get ExactName(service_fixture), key Integer7 under admitted namespace. Positive result must be actual Found(Integer 9007199254740993), expected snapshot frontier2/catalog1 under original observed commit stamp with no intervening writer; report captured stamp only where existing owner exposes it. Repeat independent Get key8 under fresh read returns actual authorized NotFound, not converted denial. Role remains generic over associated request type but app exercises fixed Get only; do not claim broader routes, SQL, Q0, writes by service or public clients.
**Shutdown and output:** before closing, app disposes actual typed read result custody after comparing exact numeric owner values; record measured observations only. Shutdown fences service ReadyLocal→Draining, then uses existing public Core Close(&DatabaseHandle, Deadline) under exact admitted local deadline and owner cleanup; retire handle only after confirmed Closed. DrainIncomplete/Unresolved retains original service custody and supports only explicit same-instance cleanup continuation, no new Ready. No direct call to EnginePort private close-admission permit. No deadline or unknown cleanup is converted to success; unresolved marks NeedsRecovery and retained custody. Fresh invocation creates fresh empty instance before own bootstrap, no durable claims. Only after actual two read results, successful End and Close, expose human-readable bounded label "SERVER-LOCAL1 local volatile fixture complete" and exact returned value in decimal text (owner numeric formatting route, never binary64); report actual frontiers/absence and zero network/physical store/durable receipts, fail nonzero on observed owner error, label unresolved cleanup separately. Test oracle expected values independent of actual returned values; output sink error cannot change owner fact. No external data or service left running. This is one-shot actual local service acceptance target, not mock state-machine certification and not a general user-facing service or actual transport provider.
SERVER-LOCAL1 is a separate proposed default-off actual local service composition on existing apps/samueldb-server/src/main.rs binary target samueldb-server, package proposed samueldb-server-app (distinct from owner library samueldb-server). Explicit compile selector server-local1-reference only; no automatic feature union with server-life0-reference, W1-HELLO-CODEC0, W1-INERT0, W1-HSSTEP0, TLS, G2/ID1, Q0 or protected runtime. App direct normal edges exactly server (server-local1-reference), core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security (each g1-v defaults off), identical approved host-owner factory basis as existing embedded example plus explicit Server edge. Core/registry/resource/error serve vetted admission/scope/budget, transaction/storage-memory provide actual injected owner adapter/provider, types/numeric/model/schema provide actual exact declaration/key/value/read carriers, security provides approved synthetic local principal/policy. App has no direct encoding, platform, WAL, protocol, query or other storage edge. Server library selects exactly lib.rs, server.rs, admission.rs, request.rs, shutdown.rs, only Core/g1-v and Error/g1-v direct normal edges within existing owner ceiling. Core supplies existing Resource RequestGrant identity via Core re-export; no new Resource edge or duplicate authority. Included Server branch statically receives already admitted core generic DatabaseHandle, delegates read End and close, does not import concrete types, transaction, security, storage or listener. All inherited sixteen G1-V native owner packages use exactly Rev156 graph + Rev157 selected source roles (135 normal library roles, excluding 9 verification-only testkit); no direct dev/external/build/proc-macro dependencies; normal/test private same-source tests only. Native x86_64-unknown-linux-gnu, Rust/Cargo1.97.1 proposed, edition2021/resolver2; exact source closure 135+5+1=141 roles. No embedded example, no executable transport, no paths, no actual build. Existing host and prior selector preserved, no active manifest/lock/runtime.
**SL1-01:** actual private G1-V instance genesis0, CreateKV 1, Put 2, service Get7 at frontier2 yields exact >2^53 integer; another Get8 returns authorized NotFound; both End, release result, owner close -> Closed. Assert actual public EnginePort calls, actual storage-memory mutation/read and Core policy, no testkit/fixture truth table substitute; no real listener, filesystem, durable receipt. SL1-02: injected actual owner grant refusal before or during bootstrap prevents ReadyLocal, cleanup tracked; no fabricated Get expected result. SL1-03: foreign/expired scope denied through actual owner; no direct private memory read. SL1-04: reserve/End failure and close uncertainty retain unresolved custody, no successful completion; owner admission closed before any attempted new read. SL1-05: selector wrong/extra args/wire/durable profile never starts host factory; exact normal graph no testkit/transport and default disabled. Actual build/host/runtime all NotRun.

Exact inherited sixteen G1-V normal source role inventory (copied from the established selected local profiles; no Testkit):

| Package | Existing selected src roles | Count |
|---|---|---:|
| samueldb-catalog | catalog.rs, dependency.rs, lib.rs, metadata.rs, namespace.rs, object.rs, object_id.rs, transaction.rs, validation.rs, version.rs | 10 |
| samueldb-core | capability.rs, context.rs, database.rs, database_builder.rs, database_descriptor.rs, database_id.rs, identity.rs, lib.rs, lifecycle.rs, prelude.rs, version.rs | 11 |
| samueldb-encoding | canonical.rs, compatibility.rs, composite_encoding.rs, decoder.rs, encoder.rs, format_version.rs, lib.rs, numeric_encoding.rs, type_encoding.rs, validation.rs | 10 |
| samueldb-error | diagnostic.rs, error.rs, error_category.rs, error_code.rs, error_context.rs, lib.rs, result.rs | 7 |
| samueldb-model | adapter.rs, key_value/entry.rs, key_value/mod.rs, key_value/namespace.rs, lib.rs, model.rs, model_descriptor.rs, model_id.rs, relational/column.rs, relational/constraint.rs, relational/mod.rs, relational/row.rs, relational/table.rs | 13 |
| samueldb-mvcc | conflict.rs, lib.rs, retention.rs, snapshot.rs, version.rs, visibility.rs | 6 |
| samueldb-numeric | arithmetic.rs, bigdecimal.rs, bigint.rs, bigrational.rs, comparison.rs, conversion.rs, digit_count.rs, formatting.rs, lib.rs, limb.rs, parsing.rs, precision.rs, sign.rs | 13 |
| samueldb-platform | capabilities.rs, lib.rs, memory.rs, memory_provider.rs, platform.rs, provider.rs | 6 |
| samueldb-registry | compatibility.rs, descriptor.rs, lib.rs, negotiation.rs, provider.rs, registration.rs, registry.rs | 7 |
| samueldb-resource | accounting.rs, admission.rs, backpressure.rs, budget.rs, estimate.rs, lib.rs, reservation.rs, usage.rs | 8 |
| samueldb-schema | compatibility.rs, constraint.rs, field.rs, lib.rs, schema.rs, schema_id.rs, schema_version.rs, validation.rs | 8 |
| samueldb-security | authorization.rs, lib.rs, permission.rs, policy.rs, principal.rs | 5 |
| samueldb-storage-api | batch.rs, capability.rs, config.rs, engine.rs, error.rs, instance.rs, iterator.rs, lib.rs, transaction.rs | 9 |
| samueldb-storage-memory | engine.rs, lib.rs, snapshot.rs, store.rs | 4 |
| samueldb-transaction | commit.rs, durability.rs, isolation.rs, lib.rs, manager.rs, rollback.rs, state.rs, transaction.rs, transaction_id.rs | 9 |
| samueldb-types | lib.rs, optional.rs, record.rs, scalar.rs, type_descriptor.rs, type_id.rs, type_version.rs, validation.rs, value.rs | 9 |

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [main.contract.md](../../apps/samueldb-server/src/main.contract.md) · [Cargo.toml.contract.md](../../apps/samueldb-server/Cargo.toml.contract.md) · [server.md](crates/server.md) · [Cargo.toml.contract.md](../../crates/samueldb-server/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [365-r054-secure-listener-contract.md](365-r054-secure-listener-contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [lib.contract.md](../../crates/samueldb-core/src/lib.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../crates/samueldb-model/src/model.contract.md) · [engine.contract.md](../../crates/samueldb-storage-memory/src/engine.contract.md) · [lib.contract.md](../../crates/samueldb-server/src/lib.contract.md) · [server.contract.md](../../crates/samueldb-server/src/server.contract.md) · [admission.contract.md](../../crates/samueldb-server/src/admission.contract.md) · [request.contract.md](../../crates/samueldb-server/src/request.contract.md) · [shutdown.contract.md](../../crates/samueldb-server/src/shutdown.contract.md).

**REQ-0B9FFC3A78E159910166-R196-01.** The positive local service app MUST compose actual approved G1-V owner APIs, gate typed service reads on real eligible lifecycle evidence, and dispose them through owner shutdown; no mock result or remote service capability.

**TEST-0B9FFC3A78E159910166-R196-01 (NotRun; verifies REQ-0B9FFC3A78E159910166-R196-01).** SL1-01–05: verify actual bootstrap commits, exact returned >2^53 integer and independent absent key under owner path, read End/close, negative grant/scope/cleanup/default/graph controls. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
