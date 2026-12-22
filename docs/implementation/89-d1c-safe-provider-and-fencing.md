---
document_id: "SDB-DOC-1644DC2B9C150F74859D"
title: "D1C native provider, safe file I/O and writer fencing"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 159
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/89-d1c-safe-provider-and-fencing"
contract_level: 3
design_path: "docs/implementation/89-d1c-safe-provider-and-fencing.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1644DC2B9C150F74859D-R159-01"]
test_ids: ["TEST-1644DC2B9C150F74859D-R159-01"]
referenced_requirement_ids: []
prior_document_sha256: "dca5457c2351a8887926d54516996cd0b0f6dcd3c1cee01911d2d22c6eef201d"
source_revision: "Rev145"
coverage_status: "R159 G2-D1/D1C scoped durable reconciliation; D4 remains held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ce48e27606762f6b728422117e27777f1f8787340f510f487100f9c7c84cc1ce"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-1644DC2B9C150F74859D-R159-01","test":"TEST-1644DC2B9C150F74859D-R159-01","status":"NotRun"}]
---

# D1C native provider, safe file I/O and writer fencing

**Revision 052:** [Scoped design refinement](351-r052-native-physical-evidence.md); applies only to the named first profiles.

**Revision 019 proposal.** This is a candidate local implementation contract for G2-D1/D1C in the existing storage-api, native storage and platform crates. It adds no bytes to F1, publishes no production filesystem support, and covers only a private synthetic store root. G1-V is a separate explicit memory profile with no disk claim.

## Qualified provider admission

Require a matching effective tuple (provider ID, profile/version, build/toolchain, OS/kernel, filesystem and mount class, device and cache/barrier mode, approved provisioned root). Capability evidence must prove exact-range I/O, exclusive writer ownership, file-content barrier, atomic same-parent descriptor replace and directory-metadata barrier. The mask in Store.meta only declares requirements; it cannot attest the host. If evidence is missing, stale, mismatched or weaker than requested, refuse durable open. A reconnected/changed mount is not the same admitted root merely because its name looks equal. No fallback to another provider, to volatile storage or to plaintext protected data.

D1C uses `Store.meta` at the root, `lock` as the fixed writer-lock anchor, `CURRENT.A` and `CURRENT.B`, `manifests/man-{generation}`, `data/obj-{writer}-{id}` and `wal/log-{writer}-{id}`; writer is 32 lowercase hex digits for nonzero 16-byte WriterID, numeric IDs/generation are minimal unsigned decimal with 0 reserved for genesis generation only. D1’s Store.meta spelling is controlling over the older generic lowercase illustration in [native storage](03-native-storage-protocol.md). Reject conflicting case aliases, symlinks, mount aliases outside qualification and path-derived identity. Staging for atomic descriptor replacement is a fresh provider-created file in **the destination slot’s own directory**, not a cross-directory move. Immutable member names are exclusively created; prior names never overwritten to fix interrupted staging. Never create data authority by scanning filenames.

Bootstrap and recovery may use safe std checked I/O if the selected target actually supports the guarantees. The official [Rust File documentation](https://doc.rust-lang.org/std/fs/struct.File.html) defines sync and locking APIs, including that dropping a file does not ensure persistence. Linux’s [fsync contract](https://man7.org/linux/man-pages/man2/fsync.2.html) distinguishes file data from the containing directory entry. These references do not qualify a particular filesystem, drive, toolchain build or directory-handle behavior. Standard advisory locks only help if all approved mutation paths participate; exclude arbitrary external writers and untrusted path replacement. Do not patch with unsafe/FFI, mapping, timing heuristics or renamed lockfiles.

## Lease and operation receipts

- Acquire exclusive lock on the provisioned stable anchor before validation, mutation or writable reopen. Hold the live lock object and fence epoch through outstanding I/O and all mutation authority. Merely creating the lock file is not a fence; never delete, replace or rename the locked anchor while active. Busy contention is a refusal. Losing proof of ownership immediately stops admission and fences the handle; do not release until inflight work is drained or the qualified provider proves it can no longer alter the root.
- The typed fence identity binds root, provider and open generation/incarnation. All mutable write routes are joined through one owner; scoped operation receipts bind that same identity and their exact file/range or directory/operation sequence. Facts from different files, handles or fence epochs cannot be combined to claim a barrier. A fresh runtime WriterID after takeover is necessary but not sufficient to prove exclusion.
- Read exact named ranges with checked lengths, file identity verification and typed EOF; EOF only becomes a valid active suffix through recovery rules. Short writes loop only under a single tracked authority and offset when the partial count is known. No progress, resource exhaustion or ambiguous error cannot become a committed result. After possible terminal submission, do not blindly restart the append using a fresh offset or request.
- File barrier evidence covers the exact file bytes/length and content ordering under the admitted fence. Directory barrier evidence follows the authorized namespace change in that exact directory, including required ancestors on genesis if newly created. File barrier alone does not make a new file reachable. Readback verifies identity/bytes but does not replace either barrier.
- Metadata changes and staged-root switches never create transaction authority. The coordinator owns the durable receipt and publishes authorized visibility only after verified terminal record and matching barriers. Potential terminal I/O without proof yields UnknownOutcome; no compensating abort, no guessed retry under a new identity, and no durability claim from cached data.

Seams: [platform filesystem](../../crates/samueldb-platform/src/filesystem.contract.md), [storage capability](../../crates/samueldb-storage-api/src/capability.contract.md), [native I/O](../../crates/samueldb-storage-native/src/io.contract.md), [WAL flush](../../crates/samueldb-wal/src/flush.contract.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L19: literal candidate | Review context |
| Behaviour | L15: Lease and operation receipts | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: D1C native provider, safe file I/O and writer fencing | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L20: literal candidate | Review context |
| Resource safety | L19: literal candidate | Review context |
| Security | L20: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L13: literal candidate | Review context |
| Traceability | L9: literal candidate | Review context |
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


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md).

**REQ-1644DC2B9C150F74859D-R159-01.** A completion received after fence loss MUST remain reconciliation evidence for its original scope only and MUST NOT admit a new operation, ready state, or writer generation.

**TEST-1644DC2B9C150F74859D-R159-01 (NotRun; verifies REQ-1644DC2B9C150F74859D-R159-01).** NotRun: Lose fence after submission, then deliver an otherwise matching barrier callback once. Preserve it against its original operation; no Ready, append admission, or authority promotion.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.
