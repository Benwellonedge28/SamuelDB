---
document_id: "SDB-DOC-091CC5164640D1B42B43"
title: "G2-D1C: first typed embedded implementation profile"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/70-d1c-typed-embedded-profile"
contract_level: 3
design_path: "docs/implementation/70-d1c-typed-embedded-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-091CC5164640D1B42B43-R159-01","REQ-091CC5164640D1B42B43-R160-01"]
test_ids: ["TEST-091CC5164640D1B42B43-R159-01","TEST-091CC5164640D1B42B43-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "9f5c884e32e62348d8d6731a0dea858e7d96b533b5e3c193d7491607d341e1cc"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0dd343d812564e93febe3b1ab5793890f4ed10af4dc179d99b76b34a5189dc53"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-091CC5164640D1B42B43-R159-01","test":"TEST-091CC5164640D1B42B43-R159-01","status":"NotRun"},{"requirement":"REQ-091CC5164640D1B42B43-R160-01","test":"TEST-091CC5164640D1B42B43-R160-01","status":"NotRun"}]
---

# G2-D1C: first typed embedded implementation profile

**Revision 052:** [Scoped design refinement](355-r052-durable-implementation-handoff.md); applies only to the named first profiles.

**Revision 013 proposal; synthetic use only.** D1 defined durable containers but left catalog record interpretation open. D1C closes that gap for a bounded relational/key-value slice: create a typed object, write exact values, reopen, verify, checkpoint and restore. It preserves the universal architecture and the rest of the roadmap. It does not qualify any real engine, storage provider, customer data, security profile or hardware target.

## Negotiation and compatibility

- D1C assigns candidate **Store.meta mode 2**, at byte 56 with a recomputed CRC32C. The other fields, required capability mask 7, A/B descriptors, F1 headers, WAL kinds and checkpoint envelopes are unchanged from [D1](63-g2-durable-format-profile.md). D1 mode 1 fixtures remain unchanged. Readers unaware of mode 2 return Unsupported; no in-place bit flip, dual interpretation or fallback. A D1C decoder must be selected from verified bootstrap, not from plausible CV1 bytes. A detached object has structural validation only until tied to the matching manifest, mode and store identity.
- The only admitted tenant in this profile is the **typed TenantID carrying the same 16 octets as StoreID**. This deterministic fixture binding is not the multi-tenant profile’s identity scheme. Logical object/field IDs remain independently allocated; the reserved system target in the catalog registry cannot be allocated to users. The effective policy epoch is 0 for the provisioned local fixture principal; revoke its handle by draining or fencing the fixture session, not by simulating policy updates at epoch 0. No credential, server, extension, network, encryption or live customer data is admitted. Scope checks still apply to every operation and receipt.
- Durable opening is opt-in on a qualified, single-writer provider; missing fencing/barriers or a declared feature mismatch denies durable mode. G1 may run the *same logical semantics* on explicitly requested volatile storage, but cannot issue durable receipts, open the durable directory or claim survival across restart.
- One provisioned synthetic client retry window at epoch 1 is recoverable from verified StoreID/profile provisioning and scope. No automatic expiry, rotation, or pruning in this subset; honor configured resource limits by refusing new admissions rather than discarding eligible outcomes. Verify restored receipt coverage. Other epochs and unapproved client scopes refuse before admission.
- Only typed Rust operations, one current namespace, CreateRelation, CreateKV, point reads, puts, deletes, bounded scans, transactional primary keys and SQL-free exact typing are admitted. One DDL transaction creates one object with no user data mutations in that batch. Updates replace a full typed record. SQL, non-primary uniqueness, foreign keys, ALTER/DROP, secondary indexes, history across restart, durable intent kinds, chunked data and replication remain separate gates. Accept no unsupported form as a no-op.
- A requested isolation level is not downgraded. D1C starts with snapshot reads and serialized writes using a single writer transaction from begin to terminal; implementations either admit requested serializable read-only/write transactions under the restrictions in [execution contract](72-d1c-transaction-execution.md), or refuse before admission. Data and its catalog always share the same committed frontier.

## Implement in this order

1. [Catalog descriptor registry](71-d1c-catalog-records.md): canonical bytes, namespace/identity rules and checkpoint restore.
2. [Transaction execution](72-d1c-transaction-execution.md): stage, validate, commit, cancel and resolve with one authority.
3. [Rows and keys](73-d1c-rows-keys-and-reads.md): admitted numeric types, row encoding and finite result contract.
4. [Fixtures and trace](74-d1c-semantic-vectors.md) and [qualification sequence](75-d1c-implementation-gates.md).

All features beyond this slice remain in the [master trace](MASTER-DESIGN-TRACE.md), and all new Rust paths, if later proposed, must have sibling contracts under [Safe Rust policy](52-safe-rust-and-contract-governance.md). This revision adds no Rust paths.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Ownership | L19: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L11: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L12: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L7: Negotiation and compatibility | Review section |
| Observability | L10: literal candidate | Review context |
| Testing | L10: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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

Scope: synthetic G2-D1C mode 2 only. Preserve all G1-V semantics and the assigned on-disk encoding. This design adds no authority, source dependency, format ID or runtime evidence.

Controlling design references: [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md).

**REQ-091CC5164640D1B42B43-R159-01.** MUST reject unsupported operation and value branches before any durable replay reservation or writer effect unless an established operation has already been admitted. Mode 1, explicitly volatile G1-V, and synthetic mode 2 are separate choices; matching value bytes do not switch modes.

**TEST-091CC5164640D1B42B43-R159-01 (NotRun; verifies REQ-091CC5164640D1B42B43-R159-01).** NotRun: send schema evolution, view creation, and standalone KV Null requests to mode 2 and verify refusal without descriptor, committed frontier or new receipt; feed valid mode 2 bytes to a mode 1-only opener and verify Unsupported without fallback.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md).

**REQ-091CC5164640D1B42B43-R160-01.** MUST route mode 3 only from verified fresh-store bootstrap and enforce the matching proof corridor; mode 2 fixtures keep preassigned-identity behavior and do not qualify new durable issuance. No mode switch, fallback, or G1-V receipt reuse.

**TEST-091CC5164640D1B42B43-R160-01 (NotRun; verifies REQ-091CC5164640D1B42B43-R160-01).** NotRun: A mode 2 reader refuses mode 3 bootstrap; a mode 3 opener refuses mislabeled mode 2 artifacts without the complete required proof. Explicit volatile G1-V open remains separate.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
