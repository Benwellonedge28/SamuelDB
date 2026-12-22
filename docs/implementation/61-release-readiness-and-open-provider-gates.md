---
document_id: "SDB-DOC-BF817AD05588DD435969"
title: "First durable release readiness dossier"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 159
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/61-release-readiness-and-open-provider-gates"
contract_level: 3
design_path: "docs/implementation/61-release-readiness-and-open-provider-gates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BF817AD05588DD435969-R159-01"]
test_ids: ["TEST-BF817AD05588DD435969-R159-01"]
referenced_requirement_ids: []
prior_document_sha256: "4f1fd0d960181d842aa223f4fac484c28b59316370e40518c115e4ca582e694d"
source_revision: "Rev145"
coverage_status: "R159 G2-D1/D1C scoped durable reconciliation; D4 remains held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "19aeeaf3d27229a596da2f2da53c2c932a4bdfe0df88eb7df63d92f667dbe997"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-BF817AD05588DD435969-R159-01","test":"TEST-BF817AD05588DD435969-R159-01","status":"NotRun"}]
---

# First durable release readiness dossier

**Revision 047:** [Scoped design refinement](319-r047-formal-evidence-binding.md); this takes precedence for its named first profiles only.
**Status: design, all runtime gates unverified.** The pinned repository has no engine source. A spec or ZIP acceptance is not G2 qualification. Template for future independent review; no production deployment or PR approved by this archive.
 
| Gate | Evidence to collect | Opening block |
|---|---|---|
| R1 authority and format | Versioned layout/CRC vectors, CV1 canonical/negative fixtures, admitted/denied WAL decision variants, deterministic digest replay over approved source | Unassigned wire/storage feature, unresolved ambiguity, unchecked bounds or bytes terminating after malformed data |
| R2 Safe Rust | Inventory of actual source+contracts, toolchain/dependency graph/link inputs, lint coverage and reviewed macro/build outputs for supported targets/profiles | Any unsafe/FFI inside candidate, unknown dependency provenance, unsupported recipient/runtime graph |
| R3 real storage | Measured filesystem/driver sync+rename+directory barrier or qualified alternative, writer lock/fence evidence, process failure vs simulated filesystem vs actual power-cut results | Cannot establish provider guarantees via allowed interfaces; damaged acknowledged frontier not recovered; missing medium-specific qualification |
| R4 commit and recovery | Validated SQLite-style assumptions about real storage only as reference; independent exact commit/replay outcome tests and trusted frontiers per profile | Partial visible transaction, stale authority opens, false NotAdmitted/DefinitelyAborted, outbox redelivery or unverified rollback |
| R5 typed values and authorization | Exact golden across bind, canonical encode/decode, comparisons, checkpoint/reopen, policy transition and authoritative receipt scopes | Implicit rounding/precision loss, stale scope successes, incorrect predicate/journal treatment |
| R6 backup evidence | Isolated reconstruction to named position with key/chain authority; original source unchanged, fresh writer ID, verified semantic receipts | Manifest/log gap, missing approved key, cross-tenant mix, unsupported AP1 required features |
| R7 readiness record | Named supported features and environments, evidence references, skips/unsupported paths, known residual assumptions and result confidence; independent approval before production | Claim stronger isolation/durability/licence/profile than actually verified. Never publish or run production Vimbai books based on this packet. |
 
Media/provider records need target, OS/filesystem/device, tested power and barrier behavior, durability interpretation, date/version, evidence owner and measured limitations. Safe Rust policy is not proof that an OS or drive provides qualified flush behavior. Synthetic reference path is useful before real device tests but cannot substitute. Timestamp provenance and measured timings do not change ordering/causality of durable commit positions. Doc intent and benchmark numbers are not authority to select permissive providers. Rejected runtime evidence belongs in profile documentation and operational readiness logic.

## Provider profile decisions that remain deliberately open
No default real storage volume, client secrets, production-key provider, clock reliability, commercial license decision, managed operating environment or workload quotas can be inferred from a design. These are approved operational inputs and need identity, safety evidence and scope. Keep plaintext/test crypto confined to synthetic local profiles, never fallback in protected mode. RPO/RTO require named measured scenario; no universal promises. Protocol/cluster/remote features independently qualify after embedded works, not by expanding G2's claim. A blocking provider choice produces Unsupported with a precise prerequisite, not permission to write unsafe or use mock results.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L16: literal candidate | Review context |
| Does not own | L16: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L19: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L16: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L16: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L16: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Testing | L19: literal candidate | Review context |
| Acceptance criteria | L19: literal candidate | Review context |
| Traceability | L16: literal candidate | Review context |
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

### Scoped durable design decisions and separate evidence
For the first D1C candidate, do not confuse the following design decisions with actual qualification of a concrete host or actual engine: reviewed exact selected native cell and port/dependency surface; safe local file capability mechanism and host candidate with no fallback; durable catalog identity issuance/non-reuse across restart and any admitted failed create without inferring a high-water mark from live descriptors. Existing public/candidate byte assignments remain unchanged pending a precise owner decision if a persisted allocator record or other format change would be needed. Keep partial active physical frame write resumption explicitly excluded until a separately reviewed safe procedure is available; this is an availability limit, not permission to discard acknowledged history.

Once a design cell is chosen, R2/R3 and Q1–Q6 require independently observed source/locked target and actual provider/media behavior. The complete D1 golden byte set and mode-2 documented vectors only prove document-level checks; actual engine verification, source and provider remain NotRun. No real records or production deployment follows.

Controlling design references: [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [object_id.contract.md](../../crates/samueldb-catalog/src/object_id.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-BF817AD05588DD435969-R159-01.** The durable readiness dossier MUST independently record design decisions and observed target/provider proof, leaving ordinary writable capability unavailable when either required category is absent.

**TEST-BF817AD05588DD435969-R159-01 (NotRun; verifies REQ-BF817AD05588DD435969-R159-01).** NotRun: candidate port design is documented but exact host directory barrier or allocation non-reuse witness is unavailable. Record distinct design/qualification blockers, refuse mode-2 write readiness and leave original source unchanged; no G1-V fallback.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.
