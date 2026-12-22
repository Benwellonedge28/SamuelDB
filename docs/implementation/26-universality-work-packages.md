---
document_id: "SDB-DOC-0A0A197C6337D5CBEE75"
title: "Universality work packages, authority and rollout"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/26-universality-work-packages"
contract_level: 3
design_path: "docs/implementation/26-universality-work-packages.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F05","F08","F14","F17","F19","F22","F23","F24","F27","F28","F53","F61","F62","F63","F64"]
prior_document_sha256: "64c0ef589dffa99319062bb57ac9c8eae5eceb419841845fbbdc9862043b80ef"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8f9bf707724d90f100574d73150aad23259b7650ff017471678aaedc083ed361"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Universality work packages, authority and rollout
**Revision 005 feature overlay.** The original blueprint stays at 902 paths and 49 engine crates. The additional paths below are implementation candidates, not existing files or an instruction to create stubs. “Universal” means verifiable interoperability and portable semantics within declared profiles, not unlimited resources, shared transactions across arbitrary engines, or equivalence for unknown data types.

| Work package | Owners and prerequisites | First release slice / decision |
|---|---|---|
| **F61 Lossless interchange** | encoding, schema, migration, ingestion; requires F08, F14, F27; transfer into staged native store | Inline CV1 logical mapping and dry-run first, then exact companion on F64 qualification. ADBC/other libraries are optional connectors, not core dependencies. |
| **F64 Independent archive reader** | migration/encoding own writer and spec; backup supplies verified source cut; separate offline verifier consumes published format only; requires F19, F61 | AP1 open/signature/inspect first, then logical verify and staging import. Clear snapshot/history verdicts. Protected exports and receipt history qualify separately after F22/F28. |
| **F62 Read-only federation** | query, registry, security and client adapters; requires F17, F23, F24; signed AP1 file adapter additionally F64 | Stable PostgreSQL transaction scoped to read-only and signed local file source. No foreign writes or arbitrary network strings. Explicit provenance and terminal completeness. |
| **F63 Portable functions** | extension-api, registry, numeric, resource, security, query; requires F05, F08, F23, F53 | Pure authorized validator + exact transform under reference Wasm adapter; no side effects. Hardware providers after semantic qualification. Replay materialized facts independent of plug-in. |

Implement in order F61 mapping + synthetic reference → F64 verify and import → F62 bounded read adapters → F63 portable execution. F61/AP1 are intentionally separable: mapping comparison and synthetic typed carrier work before an archive implementation; companion transport waits for AP1. No runtime federation/extension features enabled by default. A synthetic local-data workflow does not require any external service. Real endpoint/credential/tenant access is configured and authorized by operators, never invented by developer or test.

## Planned file additions
| Proposed path | What belongs there | Required evidence |
|---|---|---|
| `crates/samueldb-encoding/src/interchange.rs` | CV1 logical projection, identity and exactness envelope; no IO, no consumer financial rules | U-61 identity, rational and scale vectors |
| `crates/samueldb-migration/src/mapping_plan.rs` | Canonical capability report, consented conversion policy, exactness/companion digest verification | U-61 missing companion or changed plan causes refusal |
| `crates/samueldb-migration/src/portable_archive.rs` | AP1 assembly from snapshot/coverage receipts, atomic manifest completion, qualified staged AP1 imports | U-64 reproducible archive and same verified import outcome |
| `apps/samueldb-archive-verify/` | Independent offline tool, standalone dependency boundary; no database runtime dependency or native storage reads | U-64 statically check dependency graph and run on separate offline host |
| `apps/samueldb-archive-verify/src/reader.rs` | Bounded AP1 manifest/data stream parsing, member inventory/verification, verdict and scope report without extract-by-default | U-64 truncated/member/path/unknown-required/missing-range test |
| `crates/samueldb-query/src/federation.rs` | Source-aware IR and provenance, equivalent pushdown decisions, terminal result contracts | U-62 unsupported sorting/policy initiates safe local fallback or refuses |
| `crates/samueldb-client/src/foreign_source.rs` | Scoped connector ports, fetch/cancel life cycle, snapshot evidence and trusted egress setup | U-62 no external side effect on DDL/write/cancel |
| `crates/samueldb-extension-api/src/portable_function.rs` | Typed capability and manifest, scoped runtime port, stub-free lifecycle under registry epoch | U-63 signature/limits/determinism and output validation |
| `tests/integration/portability.rs` | Cross-machine archive/equivalence fixtures, exact vs nonexact typed transfer, role and replay | U-61/U-64 exact public conformance cases |
| `tests/integration/federation.rs` | Controlled synthetic sources, terminal/provenance and egress assertions | U-62 no hidden partial result or atomicity |
| `tests/integration/portable_functions.rs` | Scoped pure transform and CPU/provider vectors, input digest effect replay | U-63 abort, trap, denied effect and changed digest cases |

Keep AP1 verifier in a separate dependency domain; app crate can be a narrowly scoped standalone workspace for independent decoder review, not a 50th database engine crate. Any optional new adapter crate must justify the dependency boundary with a later accepted design change. Qualify and release all four features independently; passing export does not imply safely executing code or cross-system queries.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1: Universality work packages, authority and rollout | Review section |
| Does not own | L1: Universality work packages, authority and rollout | Review section |
| Requirements | L28: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L28: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: literal candidate | Review context |
| Acceptance criteria | L28: literal candidate | Review context |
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
