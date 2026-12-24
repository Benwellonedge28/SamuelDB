---
document_id: "SDB-DOC-2D0056164B90146D16DB"
title: "B1 isolated restore and fenced promotion"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 8
package_revision: 253
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/79-d1c-restore-and-promotion"
contract_level: 3
design_path: "docs/implementation/79-d1c-restore-and-promotion.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2D0056164B90146D16DB-R160-01","REQ-2D0056164B90146D16DB-R162-01","REQ-2D0056164B90146D16DB-R250-01","REQ-2D0056164B90146D16DB-R250-02","REQ-2D0056164B90146D16DB-R251-01","REQ-2D0056164B90146D16DB-R251-02","REQ-2D0056164B90146D16DB-R252-01","REQ-2D0056164B90146D16DB-R253-01"]
test_ids: ["TEST-2D0056164B90146D16DB-R160-01","TEST-2D0056164B90146D16DB-R162-01","TEST-2D0056164B90146D16DB-R250-01","TEST-2D0056164B90146D16DB-R250-02","TEST-2D0056164B90146D16DB-R250-03","TEST-2D0056164B90146D16DB-R250-04","TEST-2D0056164B90146D16DB-R250-05","TEST-2D0056164B90146D16DB-R250-06","TEST-2D0056164B90146D16DB-R251-01","TEST-2D0056164B90146D16DB-R251-02","TEST-2D0056164B90146D16DB-R251-03","TEST-2D0056164B90146D16DB-R251-04","TEST-2D0056164B90146D16DB-R251-05","TEST-2D0056164B90146D16DB-R252-01","TEST-2D0056164B90146D16DB-R252-02","TEST-2D0056164B90146D16DB-R253-01"]
referenced_requirement_ids: []
prior_document_sha256: "9d392fdca5a98d5e6a6b8e26d5e7a8d3f353c4f62a8cac3eb12147c0c4a74f7b"
source_revision: "Rev145"
coverage_status: "R253 exact local retirement/reconstruction prerequisites; independent private continuation and production authority remain open"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39016bf0566c228649eb88899de5d90c2e6cd7f02fa4eb12063e032e17c47962"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-2D0056164B90146D16DB-R160-01","test":"TEST-2D0056164B90146D16DB-R160-01","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R162-01","test":"TEST-2D0056164B90146D16DB-R162-01","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-01","test":"TEST-2D0056164B90146D16DB-R250-01","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-01","test":"TEST-2D0056164B90146D16DB-R250-02","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-01","test":"TEST-2D0056164B90146D16DB-R250-03","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-01","test":"TEST-2D0056164B90146D16DB-R250-05","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-02","test":"TEST-2D0056164B90146D16DB-R250-03","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-02","test":"TEST-2D0056164B90146D16DB-R250-04","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-02","test":"TEST-2D0056164B90146D16DB-R250-05","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R250-02","test":"TEST-2D0056164B90146D16DB-R250-06","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R251-01","test":"TEST-2D0056164B90146D16DB-R251-01","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R251-01","test":"TEST-2D0056164B90146D16DB-R251-02","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R251-01","test":"TEST-2D0056164B90146D16DB-R251-03","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R251-02","test":"TEST-2D0056164B90146D16DB-R251-04","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R251-02","test":"TEST-2D0056164B90146D16DB-R251-05","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R252-01","test":"TEST-2D0056164B90146D16DB-R252-01","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R251-02","test":"TEST-2D0056164B90146D16DB-R252-02","status":"NotRun"},{"requirement":"REQ-2D0056164B90146D16DB-R253-01","test":"TEST-2D0056164B90146D16DB-R253-01","status":"NotRun"}]
---

# B1 isolated restore and fenced promotion

**Revision 049:** [Scoped design refinement](333-r049-operator-job-contract.md); this takes precedence for its named first profiles only.

**Default branch is read-only inspection.** Same-store writable promotion is an explicitly authorized relocation, separately gated on provider support and proof of source exclusion. Copying an archive or choosing a new writer ID does not grant write authority.

## Read-only restore

Resolve the archive by expected bundle digest and source StoreID. Open in private scratch or an immutable verified reader using provider-created handles; only provider-generated names are allowed, and the original/source path is never reused. Do not unpack using filenames from archival metadata. Verify all members and scoped evidence using [B1 verification](77-d1c-b1-archive-byte-format.md) and [state comparison](78-d1c-backup-state-and-receipts.md). Expose the captured rows at its single verified frontier and allow authorized receipt resolution in the original scope. Reopening twice must reconstruct the same exact state independently. Read-only handles cannot be upgraded; any write attempt rejects before admission. Never retry or emit outside effects based on archived outcomes. Preserve the original archive and source on all failure paths.

## Eligibility and authority model

Require a qualification provider that can hold a durable, monotonic authority record **outside both source and target directories**; it must mediate writer startup, exclusive writable handles, grant revocation and in-flight writer drain. A local path lock, process ID, lease wall-clock expiry, filename rename, user declaration or bit in an archive is not enough. No cross-node default provider is presumed. With unavailable/unproven enforcement, retain read-only inspection and return UnsupportedPromotion. This contract specifies what a provider must prove, not a shipped authority service.

The scoped record keys on StoreID and contains monotonic fencing generation, admitted root identity (not its name), admitted WriterID, transfer phase and transfer ID, and expected final source cut binding (manifest digest, commit/catalog/policy frontiers and outcome state digest). CAS compares the full previous authority state. All operations have an authorized transfer ID and expected generation; duplicate request resolves that transfer’s recorded phase. Generation cannot wrap. The provider must ensure stale writable I/O stops before declaring exclusion: re-checking a token only before a gap in which old I/O can still reach disk is not sufficient.

## Ordered relocation, no implicit fallback

| Phase | Required steps and successor | Crash / retry |
|---|---|---|
| SourceAssigned | Confirm grant pins the authorized source and profile. Request freeze through provider; no new write admissions. Drain source sessions and resolve all terminal decisions; if state is unprovable, stop. | Old authority is not revoked until proven drain. Never start target. |
| FrozenSource | Re-capture the latest complete B1 cut under source exclusion from new work. Compare full cut against candidate, including abort-only changes and physical coverage. If different, refresh the archive from this final cut or refuse; do not silently use older state. | Re-entry is via same transfer ID and authority record. No guaranteed completion on a lost fence. |
| NoWriter | CAS to a higher fence with no active writer after provider proves old I/O cannot continue. Retain durable frozen-cut and original authority evidence. | Neither directory accepts writes. Safe retry only by verified authority lookup; operator escalation for uncertain CAS. |
| TargetPrepared | Verify archive/cut in a new target within the same allowed qualified provider scope (including Store.meta provisioned provider ID). Stage exact pinned Store.meta, selected slot/manifest and referenced objects. Allocate new WriterID and unused file ID, create/sync a header-only active WAL anchored to the same sealed predecessor. Publish a new successor manifest at archived generation + 1, binding the archived manifest digest as parent; replace only its parity slot via the normal directory barrier. Entries, checkpoint and coverage are otherwise unchanged; the old active header stays unreferenced by the successor. The archive is immutable. | No general database writer grant. Recovery tooling verifies archived and successor slots, exact predecessor and unchanged state. Interrupted unpublished staging can be preserved then rebuilt into a different fresh root. |
| TargetAssigned | Independent verification must confirm the same store, exact cut/outcomes, clean successor and empty new active WAL. Grant target exclusive authority via CAS at a higher generation only after those proofs. Admit through ordinary qualified open; source checks must reject old grants. | Crash before grant: target still not writable. Crash after grant: recover target only, verify authority; never re-enable source by local rollback. |

No replay or fresh execution of archived requests is needed for relocation; preserve scope and eligible receipts unchanged. The operation is not a supported branch, import into a new StoreID, rolling failover, split-brain merge, lossy recovery, or arbitrary historical restore. Those have different authority and compatibility designs. Restore drill success alone cannot prove any promotion is safe.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L11: Eligibility and authority model | Review section |
| Does not own | L11: Eligibility and authority model | Review section |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | L17: Ordered relocation, no implicit fallback | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: B1 isolated restore and fenced promotion | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L27: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L9: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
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


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Same-StoreID promotion MUST gate on exact allocation ledger and H plus independently verified exclusive authority; mode 1/2 cannot upcast. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-2D0056164B90146D16DB-R160-01.** Same-StoreID promotion MUST gate on exact allocation ledger and H plus independently verified exclusive authority; mode 1/2 cannot upcast.

**TEST-2D0056164B90146D16DB-R160-01 (NotRun; verifies REQ-2D0056164B90146D16DB-R160-01).** Strip an aborted allocation from otherwise valid restored image; refuse; when restored exactly, live original writer still blocks promotion.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Documented restore MUST preserve mode2 relocation as the old contract only; mode3 B1-ID1/H1-ID1 may publish isolated inspection evidence but cannot promote, relocate writable, claim fresh authority or upcast mode1/2. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](409-r067-restore-governance-barrier.md).

**REQ-2D0056164B90146D16DB-R162-01.** Documented restore MUST preserve mode2 relocation as the old contract only; mode3 B1-ID1/H1-ID1 may publish isolated inspection evidence but cannot promote, relocate writable, claim fresh authority or upcast mode1/2.

**TEST-2D0056164B90146D16DB-R162-01 (NotRun; verifies REQ-2D0056164B90146D16DB-R162-01).** Inspect an exactly verified same-StoreID mode3 archive then request writable relocation and a mode2 bit-flip; both refuse without native root modifications.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.

## Revision 250 — approved direction: explicit relocation and new-database import

The owner selected both future writable restore modes as separate designs on 2026-12-23. This approves the distinction and direction, not a live transfer, new provider, dependency, default selection, or runtime qualification. The existing mode-3 B1-ID1/H1-ID1 read-only restriction still controls all currently selected runtime paths. Existing R160/R162 requirements retain their meaning. The writable modes below are future named profiles; their concrete independent authority interfaces and provider qualification must be completed before implementation admission.

### Ownership, scope and mode invariants

| Mode | Logical identity | Source writer | Destination authority | Original receipts |
|---|---|---|---|---|
| InspectArchive | Source StoreID is immutable evidence; inspected view has separate read-only custody | May continue independently when archive retention is qualified | None; only present-policy-authorized read-only inspection | Resolve as source historical evidence under current authorization |
| RelocateSameStore | Same independently verified StoreID; fresh root, WriterID and runtime incarnation | Freeze, drain and prove old I/O irrevocably excluded for the old authority generation | Independent durable monotonic authority CAS outside both roots; successful assignment after target verification | Original scope and terminal evidence preserved without request replay |
| ImportNewStore | Independently minted, globally distinct target StoreID; fresh target allocation and incarnation | Unmodified; may remain admitted under its own independent StoreID | Independently approved destination creation and writer admission; source archive grants no target authority | Original source receipts never become target commit outcomes; retain source-only provenance when authorized |

**REQ-2D0056164B90146D16DB-R250-01.** The requested mode MUST be explicit, stable for the original operation, and part of every authority/evidence comparison. A mode mismatch MUST refuse before target mutation. InspectArchive cannot transition into either writer mode by changing a flag or calling another open function on its existing view. Relocation and new-store import are not fallback modes for each other. A different mode or target requires a separately authorized original operation.

Backup and Recovery own exact source cut, archive coverage, replay and materialized inspection evidence; they own neither source writer exclusion nor target authorization. The identity/registry authority owns scoped identity allocation, current incarnation and exact provider binding; Storage Native owns checked physical layout and qualified persistence; Catalog/Schema and model owners own target object/field mapping and semantic reconstruction; Transaction/WAL own actual target commit outcomes; Security and Governance own current scope, import/export authorization, retention, privacy and policy. Temporal owns selection/proposal and historical semantics only. Platform owns verified physical operations not writer authority. No crate manufactures other owners' evidence from a path, success bit, copied identifier, checksum or read-only marker.

### RelocateSameStore

Inherit the ordered relocation in this document without weakening any requirement. The external authority key is the exact StoreID; a transfer binds original operation ID, expected complete predecessor record and source+destination root identities. The monotonic generation and original transfer lifecycle MUST survive process restart. CAS must mediate startup and the lifetime of all admitted writable I/O; no stale write may complete after the provider's exclusion terminal. Source freeze stops new admission and waits for in-flight terminal resolution; uncertain operations keep the transfer unresolved. Re-capture and verify the exact final source cut and seal/coverage rather than trusting an older archive. At NoWriter no writer exists; stage the fresh target with new WriterID/file ID and successor manifest and verify the complete old/new graph. Only the independent authority can assign the new root at a higher generation; the target then opens through its ordinary qualified admission. Never reactivate the excluded source as rollback. A separately authorized later relocation is itself a new monotonic transfer. Old runtime handles are rejected even with equal logical StoreID. A local registry claim and cooperative root lock are valuable local controls but cannot prove external exclusion or authorize relocation.

### ImportNewStore

**REQ-2D0056164B90146D16DB-R250-02.** A new-store import MUST bind the immutable verified source archive/extent and exact permitted cut, current source read/export authorization, independent target create/write authorization and a newly minted target StoreID. Reject source-equal or previously issued target identity, aliased physical destination, unknown retention/rights/mapping or unverified type semantics. Never copy source Store.meta/CURRENT/WAL into a writable target and patch identifiers. Initialize a genuinely new independently verified target genesis and use ordinary target mutation, allocation and durability owners to construct the imported logical state. Source live grants, source principal credentials, writer/incarnation, MVCC root/pins, allocation high-water, operation dedup ledger, commit IDs, aborts, reservations and terminal receipts MUST NOT become target runtime authority. If imported as permitted historical evidence, identify them by the original source StoreID and original cut and keep them outside target outcome resolution.

A proposed target mapping manifest binds source and target StoreID, exact source cut and source logical identity of every selected schema/object/field; target owners choose fresh target identities through their qualified allocation protocol, and validate all typed references, schema compatibility, null/absence, large numbers and all selected supported model relationships. Deterministic enumeration and exact mapping prevent collisions and preserve semantics across references. No target mapping is inferred from display names. Unmapped mandatory references, unsupported models/extensions, incompatible policy or ambiguous encoding refuse the selected import rather than silently omit state. External references remain explicitly typed/authorized or refuse; they are not automatically redirected. Retention, privacy and disclosure rules apply to both staged and final copies. No external effect, source transaction replay or imported dedup receipt constitutes target success.

The new store may have its own subsequent timeline; this does not by itself implement MVCC branching within one store, merge, shared physical copy-on-write, distributed failover or imported historical time-travel. No source mutation is needed for a genuinely immutable qualified source snapshot. Import commit, exact mapping digest and original source provenance must be separately certified and queryable only under their own current scope.

### Proposed lifecycle and failure containment

```text
explicit operation + source cut + current authority
    ↓
Backup/Recovery verified immutable private inspection
    ↓
mode-specific authorization and owner preparation
    ├─ RelocateSameStore → external freeze/drain/CAS → exact target successor
    └─ ImportNewStore    → independent new identity/genesis → typed import
    ↓
independent readback + current authority + target terminal evidence
    ↓
ordinary admitted target handle (only after qualified owner decision)
```

For both writer modes, operation identity and expected previous state MUST be retained across interrupted work. Stage into fresh private physical ownership without overwriting or adopting an existing target; publication must be conditional, owner-verified and recoverable under the specific provider. Lost replies resolve the original operation under its authority, never manufacture another writer or commit. Partial stages remain inaccessible to ordinary writers; uncertain cleanup preserves evidence/allocated custody. Known terminal refusal releases only known owned resources. Resource allocations, copy/validation work and storage are separately accounted; no arbitrary semantic object/row/history limits, no wrap, checked sizing and explicit resource refusal without partial visibility. Interfaces must support streaming/bounded memory when the provider supports it; lack of budget is not permission to truncate silently. Recovery preserves exact source bytes, operation phase and target disposition. No external effects are replayed. Serializations are versioned, exact, domain-separated, and preserve absent versus explicit null; physical layouts cannot masquerade as another mode. No policy/grant material is restored from an old archive as current authority.

### Acceptance and remaining decisions

All tests in this subsection are proposed and NotRun. This is an approved architectural direction, not D4 for either new writer mode or a production implementation claim.

| Test ID | Test and required observation |
|---|---|
| TEST-2D0056164B90146D16DB-R250-01 | Explicit mode, exact original operation and target mismatch; reject before side effects; read-only cannot upgrade, neither writable mode falls back to the other. |
| TEST-2D0056164B90146D16DB-R250-02 | Same-StoreID relocation: stale root/writer/incarnation, in-flight old write, lost CAS reply, duplicate transfer, newer tail and uncertain freeze; only independently verified exclusion, exact cut and higher generation admit target. Source terminal receipts preserved without replay. |
| TEST-2D0056164B90146D16DB-R250-03 | New-StoreID import against same source identity, copied Store.meta, alias, prior issued identity, source receipt/cursor and source-grant injection; none can confer target authority. Source stays intact and independently usable. |
| TEST-2D0056164B90146D16DB-R250-04 | Exact target mapping with wide numeric, null/absent, references and supported multi-model fixtures; canonical order independent of enumeration; unresolved or unauthorized object/reference refuses. Verify actual postcommit target and source independently. |
| TEST-2D0056164B90146D16DB-R250-05 | Actual interruption at each durable owner boundary, lost acknowledgement, cleanup/restart and concurrent contenders; resolve original operation or remain fenced, never admit two writers for one logical store. |
| TEST-2D0056164B90146D16DB-R250-06 | Policy revoke before release; source export and destination import rights, expired bindings, retention/residency and old archived policy; no unauthorized target handle/output, source provenance never misrepresented as target receipt. |

Traceability: R250-01 maps to tests 01/02/03/05; R250-02 maps to 03/04/05/06; existing R154-02, R160-01 and R162-01 retain their separate historical tests, particularly refusal of writer promotion without qualified external authority.

Open qualification: concrete durable authority provider and externally enforced fencing protocol, storage/root identity and no-overwrite durability contract, independent identity issuance and typed mapping/atomic import interfaces, target recovery and current governance handoff, actual adversarial/provider evidence. The next implementation step remains the selected local read-only B1 inspection branch and independently verified local owner prerequisites. The two new writable profiles stay unadmitted and are not exposed, deployed, or assigned source/target production roots.

## Revision 251 — explicit external authority provider and fresh import handoff design

This refinement makes the two owner-approved R250 directions concrete enough to plan independent provider implementation and acceptance. It is not an approved production provider or a blanket additional dependency. The current selected D1C-ID1 inspection-only restriction is unchanged.

### Same-store authority provider: independently controlled admission, record and writer drain

An independently qualified single-host authority is the initial proposed provider target, suitable for sovereign/offline deployment; a replicated multi-host authority is a separate later profile. Neither may infer qualification from the selected Platform fixture. The authoritative store is controlled outside both database roots (and any restore/snapshot operation that can replace them), with separately authenticated identity and an independently verified durability and anti-rollback boundary. All database write-capable entry points MUST be mediated by it. Same-process registry exclusion, ordinary path locks, process IDs, timestamps, archive manifests and a hash chain without independent freshness cannot establish that boundary.

The provider owns the exact monotonic record keyed by StoreID: qualification/root/incarnation identity of the authority itself; checked monotonic generation; assigned physical root identity and WriterID or explicit no-writer; original transfer operation ID and immutable request binding; phase; exact original source and requested target roots; source/target grant dispositions; final frozen cut including catalog/outcomes/allocation/coverage/policy provenance and sealed predecessor; target successor-manifest and new-writer observations when verified. Database roots contain contextual observations only. Equal record bytes or a digest are not a live authority lease. Canonical serialization of a durable record is a separate provider-owned schema, not archive wire metadata or a reusable unversioned struct dump.

**REQ-2D0056164B90146D16DB-R251-01.** Writer admission, source freeze/drain, CAS and target assignment MUST share one independently qualified authority ordering. A write admission obtains an exact current generation/root/WriterID and encloses every effectful dispatch until its known terminal. A freeze atomically blocks new source admissions, without interrupting already decided writes; the provider then drains all original in-flight write/flush/metadata effects and resolves ambiguous outcomes. No previously issued old-generation handle can start or continue physical writes after the exclusion terminal. Cancellation is not proof of drainage. CAS compares the full expected prior record, never generation alone, and mutation success must be recovered through the original operation. Do not hold an authority lock across untrusted callbacks, arbitrary destructor work or unbounded resource allocation; use a counted pre-admitted lifecycle and provider-owned submission/drain mechanism. Actual generation allocation is nonwrapping and durable. If authority record, availability, observer evidence or containment is uncertain, admit no new writer and report unresolved rather than fail over to a path lock.

Proposed provider entry-point contract (names are design roles, not current Rust exports):

| Role | Input and output obligations |
|---|---|
| ObserveOriginal | Exact StoreID, independent authority expected identity, original operation; return authenticated full-record observation or typed unavailable/conflict. Never use stale cached generation to admit writes. |
| BeginWriter / SubmitEffect / SettleEffect | Exact current assigned root, StoreID, WriterID, operation and generation; provider binds a counted live effect to that admission until original known disposition. Lease release without confirmed drain does not make future assignment eligible. |
| FreezeOriginal | Original authorized transfer and full expected predecessor; atomically fence new source admission, retain exact active obligation inventory. Replay same original operation resolves same phase. |
| VerifyDrainedFrozenCut | Independent physical writer-exclusion proof, actual complete terminal obligations, latest exact source cut and sealed coverage under frozen admission; no bool supplied by caller substitutes owner evidence. |
| CompareExchangeNoWriter | Exact full current original record and independent drained/excluded source fact; durable higher generation with explicit no writer; refuse on mismatch, no fallback. |
| VerifyTargetPrepared | Original transfer/generation, fresh disjoint target root and new WriterID, exact selected cut and successor/native layout independently read back with current scope; no writable handle. |
| CompareExchangeTargetAssigned | Current NoWriter/TargetPrepared record, exact independently verified target proof and current transfer authorization; durable higher generation assignment; only this state can participate in ordinary qualified writer open. |
| ResolveTransfer | Original operation, authority incarnation and independently authorized lookup; return exact terminal/interrupted phase or unavailable; never reissue a second transfer implicitly. |

An implementable single-host candidate needs a durable transactional authority journal or other qualified CAS store under independent namespace custody. Its immutable predecessor records, checked generation, canonical encoding, operation identity, exact original outcome and publication barrier must survive actual process restart and provider-specific durability testing. It must not let ordinary writers replace authority files, retain uncontrolled write descriptors, enqueue delayed unmanaged I/O, bypass effect admission, or restore authority from either database archive. A provider may internally use stable locks, but lock acquisition alone is not record freshness, irreversible old-generation exclusion or crash-safe CAS. For hostile process/media rollback and cross-host reachability, independently verified anti-rollback/consensus and provider-enforced I/O fencing are required; no software guarantee is inferred from a private local file or cooperative lock. A production provider choice and its trust/rollback qualification remain unresolved, not silently selected by this design.

### New-store import: independent genesis and staged mapping/authorization

**REQ-2D0056164B90146D16DB-R251-02.** Source read/export scope, destination creation/import/write scope, and same-store relocation scope MUST remain separate and mode-bound. The source archive or independently verified detached provider can supply selected historical values only under current source authority. Target creation must use independently issued fresh StoreID and target authority; source and destination roots and scopes are exact and checked. A semantic mapping candidate may compare numeric IDs across different StoreID scopes without treating equal numbers as shared authority. Within each scoped catalog no collision, ambiguous parent-field scope, unmapped required member, unsupported object/type, implicit conversion or reference rewrite is permitted. A complete deterministic checked mapping is only an inert proposal against the explicitly observed source and target catalogs, exact cut and epoch, not target allocation, row output, policy, authorization, physical import or proof of a target commit.

Proposed ordered import integration:
1. Capture independently verified immutable B1/H1 source cut and current scoped read/export evidence; validate retention and independently authorized destination policy.
2. Mint the independently verified fresh target StoreID, root and initial target writer authority. Provision private target genesis beneath the target owner's qualified admission; not a patched copy of old Store.meta or WAL. Preserve source identity solely in provenance.
3. Catalog owner allocates/matches actual target objects and parent-scoped fields through existing target transaction/catalog mechanisms. Reconcile complete typed inventory against a stable source enumeration, exact target schema/epoch and source-to-target mapping. Validate numerical/type fidelity, nullable/absent semantics, exact primary/key roles and all permitted references; unsupported mappings fail closed. The target allocation ledger and fresh issuance remain authoritative.
4. The target import operation stages logical data using ordinary target mutation/validation under independently budgeted scope; do not replay source operations, source commit numbers, source grants or external effects. Exact staged state and expected source/target mapping must be independently compared. Cancelled, partial or uncertain stages remain private; no success/receipt until target terminal evidence and current permissions are jointly qualified.
5. Publish or activate the target only through its own verified owner-controlled final commit/visibility transition. The actual target commit receipt binds only target StoreID/operation and target outcome; source archive evidence remains an explicitly separate authorized historical reference. Source may stay independently writable after immutable source capture, with no source effect from target admission.

This is not same-store logical branching, merge, historical replay into an existing target, or a new cross-crate import dependency. An atomic single-visible target publication, or another explicitly approved private-staging provider protocol with the same visibility guarantee, must be separately designed and proven. For arbitrarily large data, use budgeted streaming and private staged work; never impose a semantic count cap or silently publish a partial target. Resource and compatibility refusals preserve exact provenance and original operation resolution.

### Verification and unresolved gates

The following requirements are design-only and acceptance tests are NotRun for actual writable providers.

| Test ID | Required observation |
|---|---|
| TEST-2D0056164B90146D16DB-R251-01 | Independent actual multi-process source writer held through delayed write, flush, namespace and unresolved outcome; freeze blocks further admission, NoWriter refuses until all effects settle and exclusion verified; stale original handle cannot effect I/O after assignment. |
| TEST-2D0056164B90146D16DB-R251-02 | Actual persistent authority process interruptions, CAS lost reply and competing transfer across source/target, complete predecessor mismatch including same-generation different record; resolve original, never both writers; independently observed rollback/authority-root replacement refuses. |
| TEST-2D0056164B90146D16DB-R251-03 | Exact fresh source cut/tail and selected target successor verification; original sealed coverage, allocations and current scope mismatches refuse; same-store receipts persist unchanged and no source replay. |
| TEST-2D0056164B90146D16DB-R251-04 | New store with independently issued fresh identity and exact target mapping; duplicate/collapsed IDs, incorrect per-parent field, wrong epoch/key/nullability, missing references/unsupported types, source receipt and source grant injection refused. |
| TEST-2D0056164B90146D16DB-R251-05 | Actual interruption during typed target staging/publication, exact budget shortage, policy/retention/residency change and lost terminal reply; private incomplete target not openable, original source unaffected, target-specific terminal outcome resolved rather than source replay. |

R251-01 maps to 01/02/03; R251-02 maps to 04/05. Existing R154/R160/R162/R250 restrictions and their test mappings remain separate. Local structural transition validators, inert typed catalog mapping and read-only archive inspection can be implemented and independently tested without granting writable admission. Actual external provider qualification, immutable archive retention authority, independently issued target identity/atomic import protocol and production runtime remain separate gates. Do not activate current mode-3 writer or issue new dependency without exact approved qualification.

## Revision 252 — selected local record/journal and mediated effects

The R251 independent provider interface now has scoped native implementation prerequisites. The exact local inert Registry record/intent encodings are SDBRLR01 and SDBRLI01; they are selected test/implementation-candidate wire formats, not a production persistence format. The canonical codec checks all phase-specific fields, lengths, complete predecessor and successor, generation and arithmetic, full cut and operation identity. Its completed transition candidate is inert: raw record bytes or a canonical roundtrip cannot prove authorization, durable freshness, exclusion or physical effects. StorageAPI/Core/Registry and Platform/Native selectors forward only already-existing dependency edges and remain default-off.

Platform owns a third-root local journal fixture physically disjoint from the captured actual database endpoints, using the original independent root/anchor identity and actual process-shared lock spanning each observed record and effected append. Record publication is conditional and no-overwrite, with exact full predecessor and independently reread new bytes, monotonic generation checks and provider-owned synchronization. Local retained identity and exact chain checks characterize replacement, incomplete/torn and uncertain states. In the selected process interruption experiments, the trusted surviving parent retains original exact root/anchor/initial-record evidence and independently expected current full record; a child restarts only against the captured original custody, not arbitrary adoption of an existing path. This supplies concrete local mechanics evidence; it is not an independently qualified rollback-resistant authority store or arbitrary hostile process/media exclusion.

**REQ-2D0056164B90146D16DB-R252-01.** A selected mediated Native writer effect MUST bind exact decoded original record, generation, assigned source endpoint scope and actual independent journal guard through physical dispatch and barriers. Refuse wrong destination, stale/substituted record, unqualified phase and actual source or journal mutation before dispatch. If a physical operation may already have occurred, a subsequent failed check is unresolved, not a known refusal, rollback or terminal receipt. A completed physical barrier is not database publication; actual durable target-assigned writer admission, independently verified successor layout, external exclusion and historical receipt continuity remain unqualified. Ordinary D1C paths do not inherit this selected fixture's local mechanism as global prohibition or proof of exclusion.

New-store import now includes exact checked selected detached source inventory and an independently created fresh private target genesis and actual target-owned descriptor allocation through the existing owner APIs. A successful private create terminal does not justify an ordinary target row write when Core reports DecidedUnpublished. Mapping validates the exact source inventory against the separately observed target descriptor/cut/epoch and fresh target operation scope. Typed target row/key preparation is not submitted as an ordinary row if the gate is fenced, and original source receipt or grant is never reused. Actual full row import and target atomic publication remain held; do not convert the known unpublished disposition into Completed merely to continue.

### Proposed follow-up acceptance, not production qualification

**TEST-2D0056164B90146D16DB-R252-01 (scoped local evidence separately; production NotRun).** Actual source-assigned fixture retains independent journal guard through typed Native WAL append/barrier and exact prefix verification; other root and altered journal preflight fail without new bytes. Interruption or alteration after actual submit but before barrier yields uncertain operation without ordinary receipt, exact originally submitted prefix preserved. Actual external restart/anti-rollback, stale oldwriter outside the controlled port, target-assigned ordinary admission and all production provider checks remain NotRun.

**TEST-2D0056164B90146D16DB-R252-02 (scoped local evidence separately; production NotRun).** The detached source live rows and descriptors must match full exact selected replay. Fresh target genesis independently owns actual new identifier, catalog allocation, row preparation scope and original target operation. A fenced ordinary row continuation must leave the target WAL unchanged beyond its exact earlier private terminal, and an independently reopened target must not report imported row or source-scoped receipt. Full independently authorized logical import/atomic visibility remains NotRun.

R252-01 maps to the first local control and existing R251-01 remains controlling for future actual independent authority. R251-02 maps to the second control only as a selected prerequisite. No implementation or production maturity promotion is inferred from local scope.

## Revision 253 — exact retirement and private staging continuation boundary

The previous R252 local scope remains selected-only. The original independently retained journal witness is now an observation of its exact immutable record envelope and file identity, not a retained current writer guard. Historical original-record resolution may inspect later complete records under the actual current process lock, exact full contiguous predecessor chain, original witness and current owner identity. It returns no current writer lease, receipt or semantic transfer result. An altered or coordinated rewritten predecessor/current suffix, wrong retained original identity or incomplete chain must refuse. Actual local process interruption and subsequent record observation provide mechanics evidence, not production rollback resistance or cross-host authority.

### Old-source retirement and target preparation

The separately selected old-source Registry lifetime must record retirement against its exact original source lease and operation. Known child and provider drainage are distinct from physical cut verification and independently qualified external writer exclusion. Retiring the old local registry source cannot activate the target, certify physical exclusion outside the controlled local scope, or reuse the source writer generation. A future independently admitted target requires its own qualified registry/root/authority session. Native can compare actual original retained sealed source physical manifest/coverage/tail and staged target successor manifest/header and exact original base members without publishing the target slot. Preserve semantic cut/receipt reconstruction and independent authority as separate owner obligations; a physical-only fixture is not logical state proof.

### Proposed private new-store staging continuation (requires separate qualified owner implementation)

A complete fresh-target import should support private staged work under an explicitly designated import scope, followed by a single verified visibility transition. This is a proposed architecture for arbitrary-size imports; it is not an activation of ordinary D1C-ID1, and the existing ordinary DecidedUnpublished behavior remains unchanged.

**REQ-2D0056164B90146D16DB-R253-01.** A completed private target create-only prefix MUST be independently reconstructed from the actual retained selected target WAL bytes, expected original operation identities/key bindings, complete typed replay, exact target StoreID and genesis ancestry, allocation high water and catalog epoch. An inert recovery candidate or complete physical prefix MUST NOT mint a writer admission, convert the original DecidedUnpublished state into Completed, clear the original uncertain child, or authorize further mutation. The source archive's identity, outcomes and rights do not confer target authority.

The proposed future staging owner must provide separate, explicitly selected capability and lifecycle roles:

| Role | Required semantics |
|---|---|
| PrepareImport | Independently verify original immutable source cut and source rights, fresh target StoreID and root identity, exact complete selected inventory and actual target schema mapping; register original import identity and private namespace, independent target authorization and durable retained resource custody. |
| ResolvePrivateStage | Independently read actual complete original target records and reconstruct exact known staged state against the original planned operation roster. Distinguish private completed physical decision from absent, uncertain, incomplete or conflicting effect. Original fenced ordinary gate remains fenced; no ordinary receipt. |
| AdmitPrivateContinuation | New independent selected owner session under exact private target identity and qualification, verified original known terminal/closed-owner custody, current target policy and original import plan. Never reuse stale original Core child/permit, supply invented operation result or bypass active Registry lease. Ordinary target discovery/open remains unavailable throughout staging. |
| StageNext | Dispatch only the next exactly planned fresh target operation, retaining one original counted admission and independently observed physical result. Each stage records target-specific private outcome and original import linkage, not source receipt, ordinary success or public value. Unknown effect stops progression pending original resolution. |
| VerifyComplete | Independently reconstruct the entire target from actual retained materialization and complete operation census; compare with exact original source mapped inventory, current policy/retention/residency and independent target allocations. Missing/extra row, unsupported typed value, stale epoch, collision, uncertain stage or changed scope refuses. |
| PublishImport | Separately qualified atomic owner-controlled visibility and writer admission after all original work has settled and the full private target product has been independently validated. Authorize only the new StoreID and its own new receipts; source remains unaffected. |

The continuation session must be bound to exact durable target owner identity and a dedicated private staging admission capability, sharing actual provider/registry ordering. It cannot be a boolean bypass, reconstructed public writer token, path adoption or fabricated Completed acknowledgement. If the old owner may still write, a child is unresolved or the independent new owner cannot prove actual non-overlapping private custody, no new session is admitted. This design permits bounded private streaming without arbitrary semantic count limits; no partial target becomes ordinarily visible during cancellation, resource shortage, interruption or lost reply. The final visibility transition requires its own owner and approval. A production import provider authority and independently qualified recovery-to-private-write handoff are still open.

**TEST-2D0056164B90146D16DB-R253-01 (scoped reconstruction evidence separately; production NotRun).** Actual fresh target catalog create yields a decided unpublished state; independently read original target WAL before and after ordinary owner disposition and verify exact create-only census, F/E/H and bound operations. Wrong key/digest/transaction/epoch, source reuse, malformed/torn/incomplete prefix or cancellation refuses with zero unintended effects. Actual original gate remains fenced and no row dispatch occurs. Future selected continuation must separately establish fresh independent private custody before any row, simulate old-owner overlap, uncertain lost reply and multiple stages, and verify the final independent exact mapped target with no ordinary visibility before its own publication gate. Existing R251-02/R252 test mappings remain separate.

## Revision 254 — Actual selected private retirement and exact staged comparison boundary

The R253 staged-continuation design is advanced by an explicitly default-off Core `private-staging-retirement-fixture` selector forwarding only existing D1C-ID1. The original admitted Core owner may arm its one exact counted child before selected dispatch. Only an exact original owner-reported DecidedUnpublished creates a move-only witness borrowing the original database, complete original operation and child identity. Wrong input refuses before dispatch; unknown, stale or unexpected disposition does not create a witness or reopen ordinary admission. The witness can request original owner close-admission and retirement, but no physical drain can be inferred from a caller-supplied indicator, closed handle or syntactically valid prefix. A positive original-owner drain observation retains the original Registry lease and unresolved child; ordinary close and re-admission stay fenced. This is a local selected inspection prerequisite, not a new writable continuation, operation resolution or production authorization. The actual Native import adapter has separate writer/retirement obligations; failure to consume and verify the original active WAL owner leaves the actual provider drain incomplete.

Independent Transaction verification now compares the exact retained create prefix with the separately retained complete synthetic insert-only proposed prefix, exact target scoped operation plan and typed canonical requests. Backup compares complete mapped target state, with a source-key/version bijection independently rechecked against the exact typed source inventory. Mapping reuses Catalog/Encoding expectations rather than deriving semantic conversions inside Backup. A distinct test-only physical inspection file can support F2/E1/H2 comparison with canonical proposed row bytes, while the actual Native target stays catalog-only F1/E1/H2 and ordinary row dispatch remains refused. Neither positive synthetic staged comparison nor the Core inspection witness qualifies actual row installation, actual new private writer or final visibility. Unknown effect, changed prefixes, missing/extra/duplicate association, wrong identity, grant refusal or cancellation must not yield positive staged comparison.

For same-store relocation, selected Platform cooperative exclusion now holds the actual original source and target namespace locks with the current independent journal guard and rechecks all four original directory identities. This qualifies only cooperative local current quiescence, not irreversible exclusion, historical drain, anti-rollback or production authority. Native read-only stage reacquisition independently verifies the already staged successor against exact original memberships and independently expected bytes, without recreating missing files or moving CURRENT. Separate logical cut/receipt proof and actual independently qualified owner admission are required. Existing design gates and test identifiers remain in force, including the independently selected external monotonic authority requirement.

## Revision 255 — exact private-owner drain and separate physical closed-cut evidence

The selected new-store retirement adapter must validate the original private staging child and original operation through a dedicated opaque Core retirement permit and a same-ledger cleanup grant. Transaction may consume the original local coordinator only after checking its exact scope, retained operation and complete actual committed prefix and original Catalog custody. Native consumes that sole active physical object, checks the original genesis anchors, acknowledged append/barrier and complete exact WAL prefix, disposes the retired read member with its checked release, and explicitly settles the actual original physical fence. Its move-only drain observation carries exact media, writer/object pair, length and digest and cannot create a new writer. A generic callback or caller assertion is not physical evidence. A failure after ownership is consumed is indeterminate and preserves the original unresolved operation and counted claim; it MUST NOT be retried with a new operation or broadened into ordinary close or admission. The selected static adapter must compare the genuine Native observation to independently retained exact expectations before reporting known drain to Core. A separate fresh read-only inspection is required to compare actual resulting durable state. No drain observation, even if complete, constitutes a public receipt, a subsequent private writer admission, or atomic import visibility.

Transaction's staged-prefix verifier now uses grant-charged fallible in-place heapsort over exact borrowed canonical object/key identities for duplicate-row detection. Its duplicate check advances from quadratic pairwise comparison to O(M log M) comparisons with O(M) charged indexing, preserving exact key bytes, cancellation and checked cleanup; this does not change the rest of replay's complexity or admit further operations. Backup's independent dual observation requires separate retained target scan byte backing and repeats full exact source-to-target catalog and row comparison against the same original authorized source and independent operation expectations. Complete typed multi-object comparisons are possible without registering a public importer. Two reads of a synthetic stage are still not actual row installation.

The separate same-store local authority fixture retains exact expected complete source and target physical member rosters and actual read-only file descriptors under the original dual-endpoint cooperative locks and current journal guard. Independent path readback checks complete directory membership counts, original namespace and file identities, exact mode/length/bytes, and captures independent repeated observations. A changed or substituted member, wrong roster, unexpected extra or absent member or incomplete disposal refuses. This is local physical custody evidence only. The Native authority-mediated drain checks the exact retained current SourceAssigned record while the original physical member is retired; local lock release does not establish permanent global old-writer exclusion. Logical semantic closure and independently placed rollback-resistant authority remain mandatory prerequisites before any production assignment or writable promotion. All previous same-store and new-store authority separation and fail-closed rules remain unchanged.

## Revision 256 — one-use review and exact prospective private continuation

The new-store selected Core review is separate from the prior exact actual provider drain. The sole original counted unresolved child and its adopted Registry claim must remain bound to the exact original operation and instance. Only the already-known drained original may enter a one-use owner review using a dedicated opaque permit, same-ledger fresh Resource attempt lineage and a typed independently verified current-state candidate. A positive trusted static owner review records only ReviewedClaimHeld. It is not a writer claim, terminal operation resolution, transferable token or ordinary result. Failed or uncertain review or resource settlement remains sticky and cannot run the owner callback again. In particular, R253's prohibition on opening a new session while the original child is unresolved remains unchanged.

The actual original physical identity is retained across checked local drain. A separately reacquired Native read-only inspection must verify the same original root/WAL member identity, metadata, descriptor, actual complete exact prefix length and digest and independent expected bytes, with before/after observations. Equal bytes from a distinct root, replacement member, changed bytes or missing original witness refuse; no new writer is created. For the distinct same-store local authority fixture, Platform independently retains a pre-release source cut with actual descriptors. A later exact current authority journal guard must revalidate the original namespace and exact original roster under actual cooperative lock custody. Current local observability is not irreversible external writer exclusion or semantic closure.

Transaction may construct an inert prepared prospective plan from the exact genuinely retired and independently reopened distinct target-prefix observations. It verifies complete typed create replay, catalog descriptors, fresh target-scoped operation bindings and exact canonical insert-only row request bytes, rejecting duplicates, reused original identities, wrong store or changed prefix. It retains its own checked resource custody for the exact original prefix and requested operation keys/preimages and predicts ordinal/position and frontier/epoch/high-water transitions. No proposed plan, predicted terminal or validated current state is an actual append, authoritative private stage result or ordinary commit. Backup separately compares two original catalog-only readbacks and two distinct prospective typed stage readbacks, with exact common prefix, same independent source/mapping/context/epoch/high-water and strictly advanced expected frontier/operation census. A separate synthetic prospective inspection is not actual imported row materialization. The independent actual current review must not convert the original unresolved owner into a new session. Final qualified admission, execution, physical independent complete comparison and atomic visibility remain separately required.

## Revision 257 — exact selected original private-stage resolution evidence

After the prior exact one-use reviewed state, the original Core owner may obtain one selected resolution observation through the separately bound original private-stage permit and fresh same-ledger Resource lineage. The actual trusted static owner must independently reconstruct the complete original terminal from genuine current Native read-only custody and compare the complete original operation required by Core to the independently recovered typed operation identity, object and commit coordinates. An exact known committed private stage is distinct from ordinary Completed, absence, incomplete, conflicting or uncertain effects. Negative or mismatched disposition cannot infer abort or enable a second selected resolution attempt. The observation is inert: it neither settles the original unresolved counted child nor moves its original adopted Registry claim, issues a public receipt, creates a new writer, or admits subsequent mutation. Those boundaries require an independently qualified private settlement and owner-handoff contract, distinct from ordinary D1C.

Native retains a move-only original-bound read proof borrowing the actual current read-only inspection, the genuine exact prior drain receipt and the independent expected bytes. Reading the proof returns actual retained physical member bytes rather than caller-supplied expectations; current exact identity, original source and full prefix are rechecked before and after independent semantic replay. A failed observation latches the original inspection even if changed physical bytes are restored or a foreign grant is later replaced. The original owner cannot be disposed prematurely while the proof is borrowed. Transaction retains verified exact original private create-terminal coordinates and validates the persisted operation against its full original replay identity and current independent prefix. The WAL does not carry Core's separate scope-revision authority; the current Core permit must still independently bind that element.

Transaction's selected prepared import plan may deterministically materialize the exact full checked original prefix plus the exact canonical prospective WAL Begin, Mutations and Commit frames, using the existing WAL encoding owner and previously validated target request identities. The complete candidate is independently parsed and replayed, matching the exact full planned outcome census; cancellation/resource failure or changed original prefix refuses. This is an owned, charged inert byte image, not actual WAL append, synchronization or qualified private stage effect. Backup separately requires independently retained prospective readbacks to match the exact Transaction-produced image bytes and existing original source/mapping/target expectations. Same-backing substitution or independently fabricated mismatching image cannot satisfy the selected comparison. A scratch file containing the prospective image is not the actual Native target or authority to publish it.

Platform's local physical-cut preflight replaces quadratic duplicate-name comparisons with a charged, bounded-work fallible in-place heapsort and linear adjacent duplicate verification, then releases temporary index custody before retaining original-order actual descriptors. No arbitrary semantic roster-size limit is introduced. An 8,192-name reverse-order fixture and actual 128-member physical cut verify work-budget and complete membership checks. The prior retained source witness refuses hardlink aliases, same-byte replacement and extra membership; failed original witness remains unusable under a fresh current record. The independently placed external rollback-resistant authority and permanent old-writer exclusion required by same-store relocation remain unchanged.
