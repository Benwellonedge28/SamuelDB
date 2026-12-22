---
document_id: "SDB-DOC-1AE5BDB94BAE7F1A1451"
title: "G1-V embedded reference API and snapshot behavior"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 6
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/85-g1v-embedded-api-and-snapshots"
contract_level: 3
design_path: "docs/implementation/85-g1v-embedded-api-and-snapshots.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1AE5BDB94BAE7F1A1451-R149-01","REQ-1AE5BDB94BAE7F1A1451-R149-02","REQ-1AE5BDB94BAE7F1A1451-R155-01","REQ-1AE5BDB94BAE7F1A1451-R156-01","REQ-1AE5BDB94BAE7F1A1451-R157-01","REQ-1AE5BDB94BAE7F1A1451-R194-01"]
test_ids: ["TEST-1AE5BDB94BAE7F1A1451-R149-01","TEST-1AE5BDB94BAE7F1A1451-R149-02","TEST-1AE5BDB94BAE7F1A1451-R155-01","TEST-1AE5BDB94BAE7F1A1451-R156-01","TEST-1AE5BDB94BAE7F1A1451-R157-01","TEST-1AE5BDB94BAE7F1A1451-R194-01"]
referenced_requirement_ids: []
prior_document_sha256: "68eb73f2236eb4dcd9929ea8576e8169c48ff2b8d36bb9c949ca3af7335cb4ba"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "53f48225fd1b7d73be5bc9662f112dde52f682a5e32c1418b434b405e06fa9fc"
paired_requirement_tests: [{"requirement":"REQ-1AE5BDB94BAE7F1A1451-R149-01","test":"TEST-1AE5BDB94BAE7F1A1451-R149-01","status":"NotRun"},{"requirement":"REQ-1AE5BDB94BAE7F1A1451-R149-02","test":"TEST-1AE5BDB94BAE7F1A1451-R149-02","status":"NotRun"},{"requirement":"REQ-1AE5BDB94BAE7F1A1451-R155-01","test":"TEST-1AE5BDB94BAE7F1A1451-R155-01","status":"NotRun"},{"requirement":"REQ-1AE5BDB94BAE7F1A1451-R156-01","test":"TEST-1AE5BDB94BAE7F1A1451-R156-01","status":"NotRun"},{"requirement":"REQ-1AE5BDB94BAE7F1A1451-R157-01","test":"TEST-1AE5BDB94BAE7F1A1451-R157-01","status":"NotRun"},{"requirement":"REQ-1AE5BDB94BAE7F1A1451-R194-01","test":"TEST-1AE5BDB94BAE7F1A1451-R194-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
---

# G1-V embedded reference API and snapshot behavior

**Revision 085:** [Implementation handoff](416-r085-first-implementation-handoff.md#root) gives operation ownership and boundary fixtures, retaining explicit volatile admission.

**Revision 051:** [Scoped design refinement](349-r051-first-implementation-handoff.md); applies only to the named first profiles.

**Revision 018 candidate, design only.** G1-V is explicitly requested, in-process and volatile. It is the first implementation target, not a production database. It reuses the typed catalog/key semantics in [D1C](70-d1c-typed-embedded-profile.md) where stated below; it never opens D1/D1C storage, initializes a WAL, issues a durable receipt, or implies replay across restart. The product roadmap still includes durable, network, distributed and offline synchronization profiles.

## Entry point and admitted scope

An embedding host supplies a typed local principal, synthetic volatile profile, a checked policy/resource grant and approved provider handles. Bind these to the database handle and fresh in-process incarnation. Use one synthetic tenant and namespace `main`; database incarnations, tenant contexts, opaque object IDs, transaction/cursor tokens are not caller-forgeable from raw offsets. No credential lookup, implicit network listener, module execution, filesystem store, backup, SQL, extra constraint modes, online schema alteration or exported retry identity. Test run IDs stand in for local identity only; no approved cryptographic identity premise is implied.

The approved memory provider may use the **volatile subset** of the existing storage-api port in G1-V; this does not pull any G2 durable features into G1. The core consumes already injected engine/profile ports. The proposed composition crate can be adopted later for common wiring; it is not a prerequisite. Reject a required capability that does not apply before creating any handle or reservation. An attempted durable open does not choose this profile as a fallback.

## Operations and result rules

| Operation | Inputs and check | Result |
|---|---|---|
| OpenVolatile | Explicit profile, tenant/principal grant, admitted scope, effective feature/resource policy | scoped database handle, effective capabilities, empty frontier 0 and catalog epoch 0 |
| BeginRead | Valid handle, requested serializable or snapshot read, remaining deadline/budget | read handle pinned to one immutable incarnation + frontier + catalog epoch |
| BeginWrite | Valid handle, requested serializable write, grant and free exclusive writer | writer handle and base snapshot; conflicting admission returns Busy, never a second writer |
| CreateRelation / CreateKV | Valid write, current expected catalog epoch and exactly one new spec | Tentative schema operation; must be the only staged operation; no DDL/data mixing in one batch |
| Get / Put / Delete | Typed object and canonical key under captured schema; full row/value only for Put | typed Found / NotFound or staged change; explicit null only for nullable fields; Delete of absent key is NotFound |
| Scan | Valid handle with typed half-open bounds and effective page limit | complete ascending page or typed failure; continuation is a transaction-scoped pin including overlay generation |
| CommitWrite | Nonempty effective write set, valid writer ownership and held resource permits | CommittedVolatile with in-process position, or explicit pre-publication refusal; durable fields cannot occur |
| End / Abort / Close | Scoped, active handles; explicit drain rules | End releases a read pin, Abort drops uncommitted effects, and Close ends admission and invalidates all remaining local handles after drain/fencing |

D1C’s [key comparator and canonical row rules](73-d1c-rows-keys-and-reads.md) apply to typed G1-V, including exact Integer/Text/Bytes keys, exact Decimal/Rational values, and explicit Null only where allowed. Use [catalog descriptor](71-d1c-catalog-records.md) logical validation for immutable descriptors, not its WAL, frame or policy-byte rules. Two names with different valid UTF-8 spellings are distinct; no locale folding. Put of a byte-identical full value still counts as a write when staged; a net insert-then-delete on originally absent key removes the overlay entry. Empty effective write refuses without advancing position. Explicit conditional Put or savepoints are not in G1-V.

## State machine, concurrency and cancellation

- Serialize writers from BeginWrite through terminal publication and release. Reader snapshot acquisition and writer publication share a single synchronization boundary. Under that boundary acquire the pinned root plus epoch/frontier together. Existing readers keep old versions; new readers never observe half a DDL/data publication. A read-only transaction linearizes at acquisition. Do not silently implement snapshot write isolation when serializable was requested.
- Stage privately. Collapse keys against the same original base version, with tentative generation increasing only after a successful mutation. One writer sees its own staged effects; unrelated snapshots cannot. An unsuccessful stage preserves previously staged effects, but deadline/explicit transaction cancel invalidates the write and discards all unpublished changes. Old cursors fail when a successful write changes their overlay generation. Transaction close invalidates all its cursors.
- On commit validate against pinned scope and current writer ownership, reserve complete new-root and publication metadata, then acquire the publication boundary. If canceled or invalid before its final publication check, discard unpublished write, return pre-publication refusal, and release writer and pins. Switch the coherent root and frontier once with no fallible allocation in the publication step. If cancellation arrives after switch, report the known **volatile** result, never abort; process death discards the entire incarnation. Counter exhaustion rejects before wrap.
- Reference memory provider may construct a full immutable copy under grants rather than use complex incremental structures. Budget failures preserve prior live root. Admit long-lived pins only under the retained bytes grant. Recovering poisoned/inconsistent shared state by pretending Ready is forbidden; fence the handle and fail unavailable. The provider cannot mint durable evidence, and G1-V exposes no stream or status that claims historical NotAdmitted.

Use [core database](../../crates/samueldb-core/src/database.contract.md), [memory engine](../../crates/samueldb-storage-memory/src/engine.contract.md), [visibility](../../crates/samueldb-mvcc/src/visibility.contract.md) and [lifecycle integration](../../tests/integration/database_lifecycle.contract.md). The [acceptance cases](88-g1v-acceptance-and-release-order.md) specify observation boundaries.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Entry point and admitted scope | Review section |
| Ownership | L33: literal candidate | Review context |
| Does not own | L32: literal candidate | Review context |
| Requirements | L1: G1-V embedded reference API and snapshot behavior | Review section |
| Invariants | L32: literal candidate | Review context |
| Dependencies | L13: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L1: G1-V embedded reference API and snapshot behavior | Review section |
| Behaviour | L1: G1-V embedded reference API and snapshot behavior | Review section |
| Integration | L11: literal candidate | Review context |
| Concurrency | L30: State machine, concurrency and cancellation | Review section |
| Scalability | L35: literal candidate | Review context |
| Determinism | L28: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L34: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | L32: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L35: literal candidate | Review context |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | L37: literal candidate | Review context |
| Traceability | L35: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Core owns scoped handle admission/lifecycle via injected ports; Registry provides qualified candidate identity/capabilities; Schema validates proposed typed descriptors; Catalog owns committed descriptor identity/name/epoch; transaction/memory engine owns coherent one-boundary publication. Reader and writer retain their pinned scope/version/profile. No runtime authority is merged.

Controlling and related design paths: [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [02-core-api-identities.md](02-core-api-identities.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [negotiation.contract.md](../../crates/samueldb-registry/src/negotiation.contract.md) · [validation.contract.md](../../crates/samueldb-schema/src/validation.contract.md) · [transaction.contract.md](../../crates/samueldb-catalog/src/transaction.contract.md) · [database_lifecycle.contract.md](../../tests/integration/database_lifecycle.contract.md).

### Normative behaviour and paired verification

**REQ-1AE5BDB94BAE7F1A1451-R149-01.** MUST require one current qualified provider/profile and exact scope before handle/hold publication. Registering a descriptor or declaring capability is not activation; registry absence or ambiguity refuses, schema proposal remains nonauthoritative, and catalog state can only advance under the transaction owner.

**TEST-1AE5BDB94BAE7F1A1451-R149-01 (NotRun; verifies REQ-1AE5BDB94BAE7F1A1451-R149-01).** Supply two candidate providers with indistinguishable eligible priority/identity conflict: no selected handle, no grant or provider execution. With valid unique approved provider, explicit volatile open has genesis root/epoch 0; attempted stale expected-epoch create refuses. Validate descriptor as a proposal; catalog snapshot unchanged before actual commit.

**REQ-1AE5BDB94BAE7F1A1451-R149-02.** MUST publish one coherent root/catalog/frontier using current writer and held resource evidence. Immutable old readers remain old, fresh readers see only complete successor. Create-only transaction has exactly one spec; no mixed DDL/data or hidden bootstrap commit. No durable outcome or restart semantics.

**TEST-1AE5BDB94BAE7F1A1451-R149-02 (NotRun; verifies REQ-1AE5BDB94BAE7F1A1451-R149-02).** R0 pins genesis; valid relation Create under expected epoch 0 stages private object. On one successful publication catalog epoch/frontier 1. Insert exact typed row in distinct data-only transaction: frontier 2 catalog epoch 1. Reject omitted nullable full-row slot, stale writer and old overlay cursor; compare root identities and retained pin accounting before and after each attempt.

### Applicability and open decisions

No new storage format or stable schema evolution authority; G1-V inherits only D1C logical descriptor/key semantics explicitly referenced, not D1C WAL or durable receipts.

**Open before D4:** Actual atomic publication boundary, provider capability proof, event ordering, exact API and independent test execution remain open; D4 and runtime not granted.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

For G1-V Scan, validate the scoped handle and profile, typed bounds and positive caller-requested size under the applicable failure ordering. Effective page size is the admitted positive capacity bounded by policy; zero effective page capacity is a resource refusal, not a successful empty page, and must not access range data or advance a continuation. With an admitted positive capacity and validated bounds, equal endpoints yield a genuine empty range; reversed bounds reject InvalidValue. A complete page may be terminal only on exhaustion evidence for the exact pinned scope; a capacity-induced stop must not be reported as exhaustion. A partial page or unproved terminal outcome cannot replace refusal. Core delegates comparator/range work to the typed owner; no stream cursor or durable retry authority is implied.

Controlling design references: [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [iterator.contract.md](../../crates/samueldb-storage-api/src/iterator.contract.md) · [backpressure.contract.md](../../crates/samueldb-resource/src/backpressure.contract.md).

**REQ-1AE5BDB94BAE7F1A1451-R155-01.** G1-V Scan MUST distinguish a validated empty interval with positive effective capacity from a request whose effective capacity is zero.

**TEST-1AE5BDB94BAE7F1A1451-R155-01 (NotRun; verifies REQ-1AE5BDB94BAE7F1A1451-R155-01).** NotRun: On a pinned authorized typed relation with keys 1 and 2, request bounds [1,1), positive effective capacity, assert successful empty terminal page; request [1,3) with effective zero, assert resource refusal and no read/cursor progress; then [3,1) with positive capacity, assert InvalidValue.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Adopted first-build decisions

Samuel approved the seven R155 reconciliation directions on 2026-12-21. The following joins their controlling owner contracts, without replacing owner authority. This scoped amendment supersedes any incompatible older G1-V candidate phrasing; it neither edits D1C wire rules nor activates later profiles.

- Scope and identity: only explicitly requested volatile embedded instance; one synthetic local principal and tenant/main, nonforgeable instance-scoped handles; Catalog allocates nonzero 16-byte logical descriptor identities and excludes the catalog target from users. Burn provisional identifiers within the incarnation; they confer no lookup grant. Catalog/Schema own typed descriptor validation and object identity, not Core or memory storage.
- Value and encoding: exact Integer/Decimal/Rational and admitted seven scalars, canonical CV1; strict ASCII integer syntax accepts 0/-0 only as zero spellings, no leading zeros, whitespace, plus or Unicode minus. Scope and proof of canonical frame extent determine length refusals; no host-width coercion or hidden rounding.
- Typed operations: host injects a qualified concrete volatile adapter through the core-owned generic port; Core is not the Value owner or a concrete engine importer. Transaction-owned reusable adapter binds model/schema/catalog authority to the injected memory provider via Storage API. Memory receives bounded owned candidate data, never creates logical decisions. Registry verifies only declared provider/profile evidence; public readiness originates with Core after scope and initialization.
- Publication: serialized instance publication with counted old immutable root pins, checked counters, clock and granted fallible/pre-reserved allocations. A checked final publication boundary transfers coherent root/epoch/frontier together and preserves exact scope, no WAL or historical retry. All charges and old pins drain under the appropriate owning lifetime. A cancelled or invalid prepublication request cannot escape as success. Known postpublication volatile completion cannot be retroactively aborted.
- Error and resource: the Error owner defines native typed classes, stage priority and safe projection. Resource defines checked parent+child accounting and injected deadline clock; synthetic grants remain local/incarnation-scoped. No protected hosted authentication, production data, numeric wire codes or fallback.
- Build: a single named native local target, explicit approved candidate package/unit edges and disabled optional features. Actual compiler, lock, exact compiled units and evidence must later be qualified, not inferred from these declarations.

The previous R149 open note remains historical; this amendment addresses direction and interface design but not an assertion of full D4 closure. Admission must resolve exact owner references first. The same authored implementation examples and acceptance plans use the canonical operation enum and the selected profile rather than reimplementing semantics in a test or example.

Controlling design references: [object_id.contract.md](../../crates/samueldb-catalog/src/object_id.contract.md) · [validation.contract.md](../../crates/samueldb-schema/src/validation.contract.md) · [86-g1v-exact-numeric-kernels.md](86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](87-g1v-resources-errors-and-cv1.md) · [lib.contract.md](../../crates/samueldb-core/src/lib.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [transaction.contract.md](../../crates/samueldb-storage-api/src/transaction.contract.md) · [store.contract.md](../../crates/samueldb-storage-memory/src/store.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../ci-cd/BUILD.md).

**REQ-1AE5BDB94BAE7F1A1451-R156-01.** An admitted G1-V entry-to-publication integration MUST carry one exact profile, adapter identity, tenant/incarnation context and current owner grants through every stage without substituting another provider or independently constructing a caller-visible success.

**TEST-1AE5BDB94BAE7F1A1451-R156-01 (NotRun; verifies REQ-1AE5BDB94BAE7F1A1451-R156-01).** NotRun: Admit a volatile adapter for instance A, provision a descriptor whose create is later cancelled and burn its allocated ID. Retry authorized create with the same name under the same instance but a new ID; old opaque handle cannot bind. While a genesis reader remains pinned, verify only the successful create advances frontier and catalog epoch exactly once, typed result is CommittedVolatile, and the observer sees no durable calls.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### Lifecycle result reconciliation

The combined End / Abort / Close row is a summary, not a shared unit-valued result type. End consumes an admitted read handle, returning unit only once its own pin closure is acknowledged; an admitted child already holding an independent borrow retains required physical protection until drain. Abort consumes the unique write handle and returns transaction-owner AbortedVolatile only after authoritative proof no root publication occurred and disposal responsibility is retained or settled under the specified cleanup contract. It cannot report abort for a known published write; cleanup alone is not a transaction decision. Close is Core lifecycle control: atomically fence admission for the exact incarnation and return Closed only once all required owner drains have completed, or DrainIncomplete with a bounded deadline and an internal non-admitting cleanup obligation. Neither is a durable receipt or permission to revive the handle. A repeated permitted cleanup step may complete the original drain, never start a fresh mutation or new incarnation. All public operations retain native G1vError for typed refusals; the successful observation variants are distinct. This controls G1-V interpretation of the older joint row and the previously generic unit-success description.

Controlling design references: [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [lifecycle.contract.md](../../crates/samueldb-core/src/lifecycle.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [result.contract.md](../../crates/samueldb-error/src/result.contract.md) · [snapshot.contract.md](../../crates/samueldb-storage-memory/src/snapshot.contract.md) · [database_lifecycle.contract.md](../../tests/integration/database_lifecycle.contract.md).

**REQ-1AE5BDB94BAE7F1A1451-R157-01.** The G1-V lifecycle facade MUST distinguish End acknowledgement, proof-backed AbortedVolatile and Closed versus DrainIncomplete, while preserving exact owner drain responsibility.

**TEST-1AE5BDB94BAE7F1A1451-R157-01 (NotRun; verifies REQ-1AE5BDB94BAE7F1A1451-R157-01).** NotRun: Start reader R with live child borrow and writer W with uncommitted effect. End R prevents further access while child's root stays protected. Abort W proves no publication and returns AbortedVolatile. Request Close with a deadline before the child drains; require DrainIncomplete, no new admission and no durable receipt. After final child drain the original cleanup reaches Closed once; a fresh explicit instance cannot reuse the old handles.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 194 — Scoped design closure

SDL-K1-local is only a proposed default-off local language consumer of G1-V borrowed Read. It uses the existing authorized exact point observation on the original immutable KV descriptor and Core/Transaction's private point-attempt/sole release gate; no publicly released native Get followed by a type check, separate instance, owner or format. Native typed Get stays unchanged. Names are resolved only inside admitted namespace scope and never search foreign descriptors; NotFound is independently observed absence at the original authorized cut, not a permission or provider error. Same-instance later committed values do not replace the old root for an admitted read. If policy invalidated before final gate, no result escapes. Any end-of-reader cleanup remains on the original host; language parse success is not read authorization. Existing G1-V, Q0, SQL0/SDL0, ORDER1, D1C and other profiles stay distinct.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [138-sdl-k1-exact-key-value-lookup.md](138-sdl-k1-exact-key-value-lookup.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-1AE5BDB94BAE7F1A1451-R194-01.** SDL-K1-local MUST preserve native G1-V point ownership, snapshot and exact non-null KV semantics while keeping separate design-only capability selection.

**TEST-1AE5BDB94BAE7F1A1451-R194-01 (NotRun; verifies REQ-1AE5BDB94BAE7F1A1451-R194-01).** K1-G1: capture reader R at frontier 1 with K=Rational(1/3). Commit new value 2/3 to the same key after R. K1 under R yields exact 1/3 plus original authorized version; fresh reader may yield 2/3. Deny scope at final release; no old or new value, no fallback.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
