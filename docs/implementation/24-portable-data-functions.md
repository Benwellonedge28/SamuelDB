---
document_id: "SDB-DOC-95FF281363FE704C0507"
title: "Portable, deterministic data functions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/24-portable-data-functions"
contract_level: 3
design_path: "docs/implementation/24-portable-data-functions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F63"]
prior_document_sha256: "c21cb41461d2549da8387f46ccc8ac4c51b46fdfb9131dc25c62d688a27712eb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e4ba38668d582ce3f8de3350ca57660e54e425324b6eda9dfb26054861f3ed52"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Portable, deterministic data functions

**Revision 039:** [Candidate profile supplement](180-pure-extension-interpreter-profile.md) narrows the initial gate without silently enabling previously unsupported capabilities.
**Feature F63. Gate G6 after exact numeric capabilities, extension policy and dedicated qualification.** Use [WebAssembly Component Model WIT](https://component-model.bytecodealliance.org/design/wit.html) as a candidate typed interface description. This design does not require a Wasm engine in the Rust core, run an external artifact, or permit unrestricted code execution.

Define versioned PortableFunctionManifest: function_id and semver, code/content digest, signer and policy reference, compatible host and CV1 versions, typed input and output schema, allowed data domains and effect class, deterministic flag, allowed resource envelope, scalar/batch support and exactness profile. First supported kinds Validate(input)→{accepted,named scoped issue codes}, Transform(input)→typed value, and optional deterministic MapBatch when equivalence established. No arbitrary query, network/file, user identity, wall clock, entropy, key store, shared process memory or side effects. No callback to publish a commit. Explicit effects beyond pure validation/transformation are unsupported in this profile.

Pass typed schema and bounded CV1 bytes across interface, with named context IDs for numeric precision, scaling and time representation. Caller scope controls which fields can be passed; host validates input before entry and output after return. Reference implementation on CPU uses integer/exact tags and reviewed reference semantics; no hardware floats or custom approximate operators in first exact profile. Deterministic traps, malformed outputs, timeouts, fuel exhaustion or unsupported exactness return typed error and release allocations. Execution order and iteration over maps defined by canonical rules; ordinary wall time for deadline or scheduling is not part of deterministic result. Expose no unapproved state as an argument. Results are stable only for identical function digest/version, schema, inputs and context.

Manifest lifecycle Inspect→Signature/ScopeVerify→Stage→RunGoldens→Activate at catalog epoch→Drain→Retire. An attempted conflicting ID with changed digest requires new version/approval; historical results retain original function identity. Run against capped linear memory, stack, output bytes, instruction fuel, batch rows and wall deadline controlled by host; operator-configured effective budgets, no claim that every device has equal capacity. Any engine/compiler cache keys bind feature/digest/target+version and policy realm. Protect the host against malformed modules via mature reviewed runtime/qualification; no native plug-in fallback. For commit-time validation, attach canonical result and function digest to mutation/decision evidence and recompute when data dependency invalidates it; replay recorded materialized effects, never load/download a function during WAL recovery. Missing required plug-in means applicable feature is unavailable, not bypassed.

Optional accelerators are separate providers; outputs must match exact approved CPU reference vectors for all admitted contexts or accelerator disabled/unsupported. Benchmarks are evidence of performance only, never semantic proof. A constrained phone may refuse a resource-intensive transform rather than returning weakened results.

**Acceptance U-63:** identical scoped synthetic input uses same exact CPU/different-device fixture vectors, integer beyond 2^53 and decimal scale preserved, one noncanonical result rejected, invalid signature fails, malicious/unapproved effect denied, resource limit exhausts cleanly, catalog activation rollback/drain pinned to epoch, recovery succeeds without installed extension for recorded prior mutations. Validate physical phone and server before portability claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L10: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | L10: literal candidate | Review context |
| Data model | L4: literal candidate | Review context |
| Interfaces | L1: Portable, deterministic data functions | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L8: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L8: literal candidate | Review context |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Errors | L6: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L6: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Testing | L14: literal candidate | Review context |
| Acceptance criteria | L14: literal candidate | Review context |
| Traceability | L10: literal candidate | Review context |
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
