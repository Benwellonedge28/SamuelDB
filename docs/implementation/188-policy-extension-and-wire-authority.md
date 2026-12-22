---
document_id: "SDB-DOC-29BE8AC76B101C400D9B"
title: "Integration: separate syntax, execution and transport authority"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/188-policy-extension-and-wire-authority"
contract_level: 3
design_path: "docs/implementation/188-policy-extension-and-wire-authority.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "c09c1aa6491ceb3030a0c77d9b844d76471ce2690736f5b63d0d2cdd9d6d474c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d1dc102953ca31a549d927f27b71bc36d31579dd89d1f33c2c80c1c356ab1799"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Integration: separate syntax, execution and transport authority

**Design only.** The native policy language, deterministic function execution, and W1 are independent capability profiles. None grants the next profile by being enabled. Registration, data access, transport and durable commit remain in their existing authorities; no new security or transaction engine.

| Entry point | Can request | Cannot do |
|---|---|---|
| Native policy administration | Candidate typed change checked using the policy active before the change; auditable versioned CAS | Set trusted tenant or role from literal text, grant itself administrative authority, execute policy edits at query parse time |
| Deterministic pure function call | Evaluate typed inputs already admissible for that function/operator under the calling plan | Read a managed resource, alter policy, inspect session data, create effects, publish output, or invoke external code |
| W1 negotiated session | Authenticate separately from negotiation, then invoke an explicitly supported and independently authorized operation | Pick an old policy epoch, retry a commit based on socket state, manufacture a local capability from a transport identity |
| AUTH1 and transaction | Admit a scoped result or durable effect at the required authority boundary | Recall already admitted bytes or reinterpret immutable data history under a new meaning |

Pin exact language edition, compiled policy generation, schema/type system version, function semantics/version, transport selection, principal and current enforcement facts at their respective bind points. Canonical metadata tracks semantic inputs, not implementation artifacts such as an object address or compiled machine code. Verify before release. An unknown required module on any leg refuses that operation rather than rerouting to SQL, a remote extension, unauthenticated access, a previous epoch, or a legacy plaintext mode.

Initial policy expressions remain the bounded AUTH1 subset. Pure functions do not become usable in policy predicates, even if their arithmetic is deterministic, until a separate policy-language proof explicitly admits them. A W1 peer speaking the native language does not gain SQL fallback, privilege to install code, or policy administration by negotiation. Expose these operations remotely only after interface-specific authorization and audit tests.

For a bounded result the adapter may frame privately, then enqueue the complete authorized envelope under the AUTH1 publication fence. Writer tasks may transmit only admitted immutable data; no reading freshly mutated privileges or rebuilding the payload after that gate. Closing a session or revoking authority stops later admissions. Bound in-flight work and queued bytes separately. Credits are flow control, not security or application acknowledgment.

Commit receipt, application-level stream acknowledgement and transport delivery are distinct. Bytes admitted to TLS are not proof of delivery. StreamCredit does not assert application progress, and STREAM2's verified durable checkpoint must not advance from enqueue, socket write, retransmission, or client credit. A generic finite W1 stream is not automatically CDC; bind its upstream authority explicitly. Neither local STREAM1 nor STREAM2 syntax automatically enables a W1 stream adapter. An indeterminate wire failure may hide a committed effect; ResolveOutcome must independently verify current scope.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L18: literal candidate | Review context |
| Ownership | L1: Integration: separate syntax, execution and transport authority | Review section |
| Does not own | L1: Integration: separate syntax, execution and transport authority | Review section |
| Requirements | L12: literal candidate | Review context |
| Invariants | L18: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L12: literal candidate | Review context |
| Interfaces | L1: Integration: separate syntax, execution and transport authority | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: Integration: separate syntax, execution and transport authority | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L14: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L12: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | L18: literal candidate | Review context |
| Testing | L18: literal candidate | Review context |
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
