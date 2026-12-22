---
document_id: "SDB-DOC-928B8F0BBF5A6E907E72"
title: "Second implementation handoff: qualified single-node durability"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 159
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/355-r052-durable-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/355-r052-durable-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-928B8F0BBF5A6E907E72-R159-01"]
test_ids: ["TEST-928B8F0BBF5A6E907E72-R159-01"]
referenced_requirement_ids: ["F01","F08","F09","F11","F15","F19","F56"]
prior_document_sha256: "22cfde1b146b7358e80bb0787bba47098af323697072faf52edcb967569b3138"
source_revision: "Rev145"
coverage_status: "R159 G2-D1/D1C scoped durable reconciliation; D4 remains held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4bff33bb84960c1254b329eeef4ac38e7a4c3157ac36c2617484d73d7c70e644"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-928B8F0BBF5A6E907E72-R159-01","test":"TEST-928B8F0BBF5A6E907E72-R159-01","status":"NotRun"}]
---

# Second implementation handoff: qualified single-node durability

**Revision 056:** [Scoped design refinement](380-r056-single-group-replication-handoff.md); applies only to the named candidate profiles.

**Revision 055:** [Scoped design refinement](374-r055-recovery-and-movement-handoff.md); applies only to the named candidate profiles.

**Revision 054:** [Scoped design refinement](368-r054-first-server-handoff.md); applies only to the named candidate profiles.

**Revision 053:** [Scoped design refinement](361-r053-query-implementation-handoff.md); applies only to the named candidate profiles.

**Revision 052 candidate · F01/F08/F09/F11–F15/F19/F56.** Successor to the [G1-V handoff](349-r051-first-implementation-handoff.md), not permission to implement code now. The first durable slice uses [D1C](70-d1c-typed-embedded-profile.md), typed Rust calls and synthetic fixtures only. Keep protected keys, SQL RETURNING, richer isolation, cluster replication and special device/provider variants independently gated. Volatile success cannot stand in for durability.

| Work unit | Existing planned Rust seams | Required observable result |
|---|---|---|
| Native open and fencing | [Manifest](../../crates/samueldb-storage-native/src/manifest.contract.md), [durability provider](89-d1c-safe-provider-and-fencing.md), [platform qualification](330-r049-platform-qualification-contract.md) | Qualified root identity and writer lease precede any file mutation; capability/mode mismatch refuses; unresolved old writer or highest required damaged authority blocks Ready. |
| Commit and receipt | [WAL writer](../../crates/samueldb-wal/src/writer.contract.md), [flush](../../crates/samueldb-wal/src/flush.contract.md), [commit](../../crates/samueldb-transaction/src/commit.contract.md) | Matching submitted terminal, verified barrier, then logical publication and receipt; pre-barrier ambiguity cannot be resolved through local observation alone. |
| Recovery | [WAL reader](../../crates/samueldb-wal/src/reader.contract.md), [replay](../../crates/samueldb-recovery/src/replay.contract.md) | Reconstruct exactly one coherent cut and exact scoped outcomes. Preserve abort-only physical intervals; malformed required history quarantines rather than silently rolling back. |
| Checkpoint and restore | [Checkpoint coordinator](../../crates/samueldb-checkpoint/src/coordinator.contract.md), [B1 restore](../../crates/samueldb-backup/src/restore.contract.md) | Manifest references both typed data and outcome evidence, and old anchors survive required pins. Restore in isolated destination and compare data, catalog, receipts and authority before separate promotion. |

## Staged evidence, by order

1. Verify codec/layout and independent trace oracles on immutable bytes with version/scope negative fixtures. This proves no file persistence.
2. Fault the synthetic provider before/after append, barrier, authority replace and directory barrier. Compare visible state, returned receipts, exact stored readback and required high-water evidence on each run. Retain failing witnesses outside the serving state.
3. On an independently approved target distinguish process loss from device power loss. Record exact provider tuple, lease/namespace/barrier data, and qualified faults. Do not generalize a pass to another filesystem, profile or media.
4. Rebuild after fault and run the same Resolve twice before considering readiness. Compare target replay and prior committed receipts with independent expected inventory. B1 additionally needs independently verified isolated restore. A lost required decision or unknown provider tuple leaves that profile unsupported.

## Stop rules

If last-terminal evidence is ambiguous, fail closed or return scoped UnknownOutcome; never flatten into abort or encourage a new mutation identity. Any failure to map a producer/consumer contract or evidence obligation means don't enable the profile yet. No new planned source path or source program is introduced here.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L22: literal candidate | Review context |
| Ownership | L23: literal candidate | Review context |
| Does not own | L29: literal candidate | Review context |
| Requirements | L27: Stop rules | Review section |
| Invariants | L29: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L24: literal candidate | Review context |
| Interfaces | L1: Second implementation handoff: qualified single-node durability | Review section |
| Behaviour | L29: literal candidate | Review context |
| Integration | L1: Second implementation handoff: qualified single-node durability | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L22: literal candidate | Review context |
| Errors | L25: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L22: literal candidate | Review context |
| Compatibility | L22: literal candidate | Review context |
| Observability | L20: Staged evidence, by order | Review section |
| Testing | L20: Staged evidence, by order | Review section |
| Acceptance criteria | L20: Staged evidence, by order | Review section |
| Traceability | L23: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–20, Second implementation handoff: qualified single-node durability; L14: &#124; Work unit &#124; Existing planned Rust seams &#124; Required observable result &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

The named mode-2 D1C implementation handoff follows G1-V, not mode-1 D1 typed enablement. Before code activation reconcile the exact selected package and target graph under root and host manifests, and keep provider qualification, logical test fixtures and physical durability evidence separate. D4 stays held until graph and local seam obligations are reviewed; D5 needs actual execution and independent provider evidence.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md).

**REQ-928B8F0BBF5A6E907E72-R159-01.** MUST record graph admission separately from each stage of durable acceptance.

**TEST-928B8F0BBF5A6E907E72-R159-01 (NotRun; verifies REQ-928B8F0BBF5A6E907E72-R159-01).** Proposed NotRun: stage a model-only passing trace with absent exact D1C graph; report that trace separately and leave activation blocked.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.
