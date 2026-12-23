---
document_id: "SDB-DOC-106247E8A1533200566F"
title: "Rust contract: crates/samueldb-catalog/src/object_id.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/object_id.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/object_id.contract.md"
implementation_path: "crates/samueldb-catalog/src/object_id.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-106247E8A1533200566F-813FFB0E44","REQ-106247E8A1533200566F-6D2BA34116","REQ-106247E8A1533200566F-R149-01","REQ-106247E8A1533200566F-R149-02","REQ-106247E8A1533200566F-R156-01","REQ-106247E8A1533200566F-R156-02","REQ-106247E8A1533200566F-R157-01","REQ-106247E8A1533200566F-R159-01","REQ-106247E8A1533200566F-R160-01","REQ-106247E8A1533200566F-R223-01"]
test_ids: ["TEST-106247E8A1533200566F-A2E94225D0","TEST-106247E8A1533200566F-BD8C88C062","TEST-106247E8A1533200566F-3C46EDE415","TEST-106247E8A1533200566F-R149-01","TEST-106247E8A1533200566F-R149-02","TEST-106247E8A1533200566F-R156-01","TEST-106247E8A1533200566F-R156-02","TEST-106247E8A1533200566F-R157-01","TEST-106247E8A1533200566F-R159-01","TEST-106247E8A1533200566F-R160-01","TEST-106247E8A1533200566F-R223-01"]
referenced_requirement_ids: ["F14","F73"]
prior_document_sha256: "d7248c2790d06ec85fb815b71edaa53d086b6e4bc7249753da0bf0fbc802720e"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fba8a6efdf6f7bfd69c6de959adafe632b9c8c60b00d0e75b8a57509b71fa817"
paired_requirement_tests: [{"requirement":"REQ-106247E8A1533200566F-R149-01","test":"TEST-106247E8A1533200566F-R149-01","status":"NotRun"},{"requirement":"REQ-106247E8A1533200566F-R149-02","test":"TEST-106247E8A1533200566F-R149-02","status":"NotRun"},{"requirement":"REQ-106247E8A1533200566F-R156-01","test":"TEST-106247E8A1533200566F-R156-01","status":"NotRun"},{"requirement":"REQ-106247E8A1533200566F-R156-02","test":"TEST-106247E8A1533200566F-R156-02","status":"NotRun"},{"requirement":"REQ-106247E8A1533200566F-R157-01","test":"TEST-106247E8A1533200566F-R157-01","status":"NotRun"},{"requirement":"REQ-106247E8A1533200566F-R159-01","test":"TEST-106247E8A1533200566F-R159-01","status":"NotRun"},{"requirement":"REQ-106247E8A1533200566F-R160-01","test":"TEST-106247E8A1533200566F-R160-01","status":"NotRun"},{"requirement":"REQ-106247E8A1533200566F-R223-01","test":"TEST-106247E8A1533200566F-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/object_id.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/object_id.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed raw identity plus authority scope → stable scoped identifier or lookup

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidIdentity, ScopedNotFound or Denied

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same raw bytes from wrong namespace cannot validate as target ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Validate object domain and authority scope before lookup. Parsing does not confer authorization, and a committed dropped ID is never reassigned after GC. Recreating its name must not make the old ID resolve the replacement.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdminCreateScope and CandidateObjectID; output AuthorizedObjectIdentity. Check approved local scope and current writer generation first, then exact ID size, reserved catalog identity and duplicate registry membership before staging. Failure releases only provisional reservations, creates no catalog entry. Fixture: unused user ID passes; 16-byte system target ending in 01 refuses user allocation.

## Paired interface R092 · Q07

[Integration rule Q07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q07) · [Counterpart](../../../crates/samueldb-catalog/src/catalog.contract.md).

Q07 producer for catalog lookup. Construct canonical domain-tagged ObjectID paired with admitted store/tenant scope; reserved system target never becomes user identity. Do not treat same bytes across scopes as equal authority. Fixture: qualified valid user ID passes structural checking; copied bytes under another StoreID or catalog reserved logical target cannot become a user lookup grant.

## Implementation acceptance R094-QUERY-02

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A02 system-target reservation. With D1C tenant bound to its selected StoreID, admit distinct user object ID ending in 02 and return provisional descriptor key; then pass system target ending in 01 through same user creation route. Only the user object candidate is eligible, and no reserved-target mutation results from failed parsing or user selection. Record candidate logical ID, role and request disposition; do not expose raw other-tenant existence.

## End-to-end schedule R101-Q02-1

[Implementation schedule Q02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q02) · [Step 2](../../../crates/samueldb-catalog/src/object.contract.md#end-to-end-schedule-r101-q02-2) · [Step 3](../../../crates/samueldb-schema/src/schema.contract.md#end-to-end-schedule-r101-q02-3). Documentary acceptance only; not executed.

Q02 role 1. Synthetic D1C authorized creation under StoreID-TenantID fixture uses stable candidate logical object ID O. Validate canonical size and role, with reserved catalog target excluded from user IDs. Control same raw O under different tenant or reserved ID cannot allocate user descriptor; release provisional identity scratch without requesting durable decision. Keep stable ID and qualified scope distinct.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record exact qualified ID role, canonical bytes hash, store/tenant envelope and authorization decision for synthetic D1C fixture. Independent reserved-target check distinguishes system ID ending in 01 from admitted logical user ID, and domain comparison distinguishes identical local bytes across scopes. Allocating reserved user identity, honoring cross-tenant bytes, or reserving durable effects before refusal blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Use allowed core/types identity and declared authorized store/tenant envelope supplied by caller. Validate domain, exact shape and reserved system-target constraints before constructing typed candidate identity for catalog/object; private allocation is not catalog publication. Wrong scope, reserved user target or exhausted ID space stops allocation, never deriving a usable identity from name, foreign path, bytes in another tenant or fallback counter.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Qualified canonical unused synthetic user ObjectID in the admitted D1C scope can become provisional descriptor identity. Reserved system target, contradictory scope or exhausted allocation must refuse with no durable work. Catalog releases tentative ID only according to owner disposition; retry requires an independently authorized fresh allocation or original replay identity resolution when a decision may already exist, never infer ID from name.

## Master clause reconciliation R120 M09-063

[Pinned master clause M09-063](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L445-L445) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-063). Reviewed-partial; design only, runtime NotRun.

Represent stable object identities as typed role domains under coherent store/tenant authority; sharing identifier infrastructure does not make relational and document roles interchangeable. Copying an ObjectID payload into another model or tenant must fail scope/role qualification when used for descriptor lookup or effect. Raw equal ID bytes introduce neither continuity across incarnation nor privileges to resolve current catalog.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required only for opaque fresh-incarnation scoped logical IDs and synthetic authorized table/KV allocation, not durable bootstrap. Require checked domain/tenant/incarnation separation plus unknown and stale-handle negatives including LV8 fresh reopen; a byte-equal ID from retired incarnation must fail. Before this witness, do not hand out caller-forgeable offsets or open a broader identity mode; approved internal test fixtures are not runtime admission.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted core/types scoped identity from validated store/tenant authority; catalog allocates opaque logical IDs under its owner, not provider paths or remote credentials. No direct filesystem/storage/backend dependence for user-visible ID generation and no callback to query for namespace interpretation. Reserved target, stale incarnation or scope mismatch refuses before candidate descriptor; no replacement ID implies authorization.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

In first volatile synthetic fixture, record admitted ObjectID role with its store/tenant/incarnation basis and the lookup disposition after close/reopen. Independent test table must show O accepted only within originating qualified handle, same copied payload under new incarnation refused before row read, and reserved system role invalid as user allocation where applicable. Preserve sanitized identifiers and actual allocator/request counters, not a claim of durable provisioning.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-106247E8A1533200566F-813FFB0E44 | 12 | requirement_group |
| REQ-106247E8A1533200566F-6D2BA34116 | 17 | requirement_group |
| TEST-106247E8A1533200566F-A2E94225D0 | 22 | evidence_group |
| TEST-106247E8A1533200566F-BD8C88C062 | 55 | evidence_group |
| TEST-106247E8A1533200566F-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: typed scoped ID candidate with authorized create/lookup role, current incarnation and owner/admission proof. Output: nonforgeable logical identifier or authorized exact lookup witness; user ObjectID allocation remains catalog-owned, not generated from caller spelling, UUID text, provider path or storage address.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [object.contract.md](object.contract.md) · [catalog.contract.md](catalog.contract.md) · [transaction.contract.md](transaction.contract.md).

### Normative behaviour and paired verification

**REQ-106247E8A1533200566F-R149-01.** MUST require canonical 16-byte nonzero opaque D1C logical ID and reserved-target exclusion for user objects; validate scope/role/incarnation before lookup and unique membership before staging, never interpret raw UUID text as equivalent accepted bytes. G1-V handles remain nonforgeable within their local synthetic incarnation; no production cryptographic claim.

**TEST-106247E8A1533200566F-R149-01 (NotRun; verifies REQ-106247E8A1533200566F-R149-01).** NotRun: D1C authority synthetic scope permits unused 16-byte ID ending 02; all-zero ID, 15-byte value, textual UUID and system target 00000000000000000000000000000001 refuse user allocation. Inject same valid bytes under foreign tenant/current writer mismatch; no candidate entry, no row seek.

**REQ-106247E8A1533200566F-R149-02.** MUST preserve stable ID through qualified rename only and never recycle an existing logical ID within its type/scope. Release tentative reservation only under known owner disposition; a possibly admitted durable create stays unresolved and requires original scoped resolution rather than issuing replacement ID.

**TEST-106247E8A1533200566F-R149-02 (NotRun; verifies REQ-106247E8A1533200566F-R149-02).** NotRun: allocate unused ID as private candidate, abort before publication and observe only owned provisional reservation release. Separately simulate G1-V close/reopen fresh incarnation and present prior object token: refuse before row read despite copied bytes. For qualified D1C lost reply leave uncertain reservation fenced; original key resolves same decision rather than new ID.

### Applicability and open decisions

No ID derives from provider metadata or network credentials, no reuse/durable replay authority in G1-V. D1C reserved target is scope-specific mode 2 contract; optional distributed allocation separate.

**Open before D4:** Open: actual allocator and nonforgeability, exact error/redaction and incarnation lifecycle under implementation review; uncertain extent proof by coordinator.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### G1-V logical object identity and allocator (approved identity decision)

A logical user ObjectID is an opaque, domain-typed 16-octet nonzero value; its private representation is exactly `ObjectID([u8; 16])` with checked construction in the existing catalog identity boundary. A valid ObjectID is not an authorization token. Reject the all-zero payload and the catalog-reserved ObjectID `00000000000000000000000000000001` as user-object identities. The reserved target remains a logical exclusion in G1-V without requiring it to be materialized as a WAL, checkpoint, CV1 record or internal user object. FieldID is a different typed domain scoped to its parent ObjectID, not interchangeable with ObjectID. Display names, host addresses, raw integer values, textual UUIDs, storage offsets and provider keys do not become issued identity handles.

The catalog is the only allocator of G1-V logical ObjectIDs in an admitted fresh incarnation/tenant. Start its private candidate counter at unsigned 128-bit value 2; a state is `Next(n)` (2 ≤ n ≤ u128::MAX) or `Exhausted`. After the pre-allocation eligibility checks (current in-process instance, synthetic tenant, valid exclusive writer, expected catalog epoch, single create mode, descriptor shape/names and sufficient admitted allocation bookkeeping), reserve the next counter value under that writer/catalog allocation boundary. Encode it as its unique fixed-width 16-byte big-endian sequence in the ObjectID value. Before a provisional ID can be returned to internal descriptor construction, irreversibly advance Next by checked successor, or enter Exhausted if the issued value was u128::MAX. The allocation boundary has no fallible allocation or unchecked arithmetic between issuing and burning that counter. Preflight all bookkeeping first. A failure before issue need not consume an ID; a failure, cancellation, aborted stage or unpublished descriptor after issue MUST NOT restore or rewind the already advanced counter. Catalog publication alone installs descriptor visibility, epoch and frontier; ID allocation is not a row or catalog effect and no visible generation advances because an ID was burned. No object-specific tombstone registry is required merely to remember burned IDs; the monotone cursor/exhaustion state is retained for the whole admitted incarnation, outside immutable old-reader roots, and never rolled back with writer overlay. A new incarnation may start its own fresh counter, but cannot accept any old handle. Never interpret allocation order as authorization, commit order, descriptor epoch, visible creation count, entropy, a production globally unique ID, or a durable sequence.

On Exhausted, an otherwise eligible allocation returns the already defined checked representational exhaustion class (ResourceExhausted for identity-space exhaustion, with no new public code or partially admitted descriptor); no wrap, random retry, reuse, fallback identity or alternate allocator. Malformed raw identity bytes remain InvalidIdentity/InvalidValue as governed at the structural boundary, and unauthorized/wrong-incarnation handle refusal comes first, before registry lookups. Handle authority is separately carried by the private, nonforgeable admitted instance wrapper, tenant, logical typed role and a currently authorized coherent catalog pin; byte equality is only logical identity within that role/scope. Only an explicitly admitted local host receives a handle from the owner, without public raw-token constructors, durable receipt or export/replay capability. Other handle categories (read/write transaction, cursor) are owned by their transaction/MVCC/core lifecycles, not this allocator.

This is the selected G1-V logical allocation design: the 16-octet identity width is an approved representational domain, not a semantic limit on database size chosen by convenience. D1C logical identity validation/assigned IDs, exact CV1 descriptor bytes, reserved target WAL/checkpoint use and recovery/receipt semantics remain unchanged and separately qualified; this G1-V sequence does not allocate durable IDs or reinterpret a previously assigned D1C ID.

Controlling design references: [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [identity.contract.md](../../samueldb-core/src/identity.contract.md) · [object.contract.md](object.contract.md) · [transaction.contract.md](transaction.contract.md) · [field.contract.md](../../samueldb-schema/src/field.contract.md).

**REQ-106247E8A1533200566F-R156-01.** MUST allocate and burn each eligible G1-V ObjectID exactly once under the catalog-owned checked monotonic allocator, including IDs issued to aborted or unpublished candidates.

**TEST-106247E8A1533200566F-R156-01 (NotRun; verifies REQ-106247E8A1533200566F-R156-01).** NotRun: fresh instance begins at 2; reject invalid name before issuance without advancing allocator; stage valid object 000...002 and abort before publication; allocate next valid candidate 000...003 and commit, yielding frontier/epoch (1,1), no catalog entry for 2. Repeat a post-issue resource failure then successful create and verify no reused ID or hidden generation advance.

**REQ-106247E8A1533200566F-R156-02.** MUST refuse exact representational exhaustion without wrap and bind issued logical IDs to the admitted opaque incarnation rather than raw bytes.

**TEST-106247E8A1533200566F-R156-02 (NotRun; verifies REQ-106247E8A1533200566F-R156-02).** NotRun: inject isolated permitted allocator at u128::MAX−1; two issuances yield ...FFFE and ...FFFF, even if first aborts; later eligible issuance refuses ResourceExhausted with unchanged committed root/epoch and Exhausted state. Close and reopen fresh incarnation; present old valid logical ID via retired wrapper, deny before descriptor seek even if local counter later repeats its bytes.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### Checked create succession before logical-ID reservation (R157)
Before a G1-V user ObjectID issue, in addition to R156 eligibility, consume the owning catalog version's checked successor witness for the same expected catalog epoch and writer, and where required the coordinator's prechecked create frontier successor witness. A stale or representationally exhausted catalog successor is known ineligible and refuses before issuing/advancing the allocator, consistently with REQ-874CC0537DBD7B0FBCFB-R149-01; no name reservation or catalog publication. This is separate from exhaustion of the ObjectID allocation domain itself. Do not allocate a speculative ID to test whether an already-impossible create can publish. After an actual provisional issue, any newly discovered failure, cancellation, candidate-build refusal or failed publication burns the ID under REQ-106247E8A1533200566F-R156-01; never restore allocator cursor even though root, frontier and epoch remain unchanged. Existing ...01 system exclusion, u128::MAX valid last ID, and Exhausted state are unchanged. Core-owned opaque instance/scope permit remains mandatory; structural ID bytes and free-number availability are not grant or authority evidence.

Controlling design references: [version.contract.md](version.contract.md) · [transaction.contract.md](transaction.contract.md) · [object.contract.md](object.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [context.contract.md](../../samueldb-core/src/context.contract.md).

**REQ-106247E8A1533200566F-R157-01.** MUST check a known stale or exhausted catalog-coordinate successor before ObjectID issuance, while preserving post-issue burn independent of published coordinates.

**TEST-106247E8A1533200566F-R157-01 (NotRun; verifies REQ-106247E8A1533200566F-R157-01).** NotRun: isolated authorized fixture with catalog successor exhausted, current expected epoch matching and ObjectID Next(19); create refuses ResourceExhausted (checked representational exhaustion) before issue; Next remains 19, no visible candidate or name reserve. Separately valid successor and Next(19), inject failure after allocator advances to Next(20): no publication and 19 remains burned. Next eligible attempt uses 20. Record owner gate sequence and unchanged root/epoch/frontier.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Scope: synthetic G2-D1C mode 2 only. Preserve all G1-V semantics and the assigned on-disk encoding. This design adds no authority, source dependency, format ID or runtime evidence.

Controlling design references: [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-106247E8A1533200566F-R159-01.** MUST keep volatile issuance rules scoped to G1-V and refuse mode 2 new identity issuance if durable non-reuse evidence is not qualified. Committed descriptor IDs and reserved created positions are observations, not proof of a recoverable allocation high-water mark; do not infer one from live catalog rows or transient attempts.

**TEST-106247E8A1533200566F-R159-01 (NotRun; verifies REQ-106247E8A1533200566F-R159-01).** NotRun: after restoring valid catalog rows and outcome evidence without authoritative allocation continuity, existing IDs are readable only if the read profile qualifies; a requested create must not choose max(live IDs)+1, mint an ID, or consume catalog epoch.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-106247E8A1533200566F-R160-01.** MUST derive candidate ObjectID exactly from checked H+1 as opaque 16-octet BE, with clean H=1. Keep tentative proposal private until the exact standalone reservation is barrier-qualified and authoritatively reachable; proven surviving reservations burn ID permanently even without TxBegin. No caller-selected ID, wrap, or inference of H from live descriptors.

**TEST-106247E8A1533200566F-R160-01 (NotRun; verifies REQ-106247E8A1533200566F-R160-01).** NotRun: Start clean, qualify reservation for ...02, lose reply and recover reserve-only; opening proves H=2 and next different eligible operation proposes ...03. An unproven prefix fences; H=u128::MAX rejects before reservation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-106247E8A1533200566F-R223-01.** Pure mode3 H+1 candidate computes checked big-endian bytes from independently admitted H>=1, including max boundary. Candidate is deliberately distinct from ObjectId; no ID minted, persisted or burned by this function. Actual burn requires exact standalone reservation barrier and authoritative reachability; unknown owner state remains held.

**TEST-106247E8A1533200566F-R223-01 (verifies REQ-106247E8A1533200566F-R223-01).** Exact H=1 => bytes 2; H=max-1 => max; H=0 and H=max refuse. Original volatile allocation tests retained. Actual integrated evidence is recorded separately.
