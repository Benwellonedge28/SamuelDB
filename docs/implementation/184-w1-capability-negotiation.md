---
document_id: "SDB-DOC-66588D5C88FD0D7DA465"
title: "W1: Transport-neutral capability negotiation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/184-w1-capability-negotiation"
contract_level: 3
design_path: "docs/implementation/184-w1-capability-negotiation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-66588D5C88FD0D7DA465-R194-01"]
test_ids: ["TEST-66588D5C88FD0D7DA465-1E71C31223","TEST-66588D5C88FD0D7DA465-R194-01"]
referenced_requirement_ids: ["F21","F23","F24","F25"]
prior_document_sha256: "2b2f471f215809332197cdeeeef5757a40885e66244eb7531243d94a6c242491"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "011434e8210ff8bcaab68a1fd2793a75eae8867f35667b3a895904a1c49cc599"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-66588D5C88FD0D7DA465-1E71C31223"]}}
paired_requirement_tests: [{"requirement":"REQ-66588D5C88FD0D7DA465-R194-01","test":"TEST-66588D5C88FD0D7DA465-R194-01","status":"NotRun"}]
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
---

# W1: Transport-neutral capability negotiation

**Revision 054:** [Scoped design refinement](363-r054-connection-lifecycle-contract.md); applies only to the named candidate profiles.

**Revision 051:** [Scoped design refinement](348-r051-tenant-extension-boundaries.md); applies only to the named first profiles.

**Status:** design and qualification target only. F24 owns framing and negotiation; F25 consumes the result; F21/F23 own identity/policy. This profile does not add W1 wire fields, major versions, SDL grammar, transactions, grammar aliases or service discovery. The existing W1 wire registry remains the source of message kinds, layout and defaults.

## Contract
An adapter provides an ordered duplex byte stream, cancellation and bounded resource leases. A channel descriptor supplies transport readiness and security evidence separately from bytes. No adapter may infer frame boundaries from packets or choose the negotiated version. Model tests can supply an in-memory stream plus synthetic scoped security evidence; this qualifies the machine, never an actual protected transport. Listeners, TLS, deployment and all adapter-specific guarantees qualify separately; absent Safe Rust qualification, the adapter is unavailable.

States: AwaitHello → NegotiatedUnauthenticated → SessionBound → Closing → Closed. Pre-auth admission uses independent small, configured resource grants. Validate existing Hello versions, required/optional features, and frame limits before expensive allocation. From the intersection of local policy, both offers and actual runtime capabilities, pick a supported version using the registered policy and advertise the actual effective limits. Required unsupported features refuse; optional unsupported features stay absent. Advertised limits cannot raise either side's limits or local resource grant. Bind peer-offer evidence and selected settings to a connection-local receipt; no capability change in the middle of an admitted operation. A later policy change can close affected operations without renegotiating in place.

## Acceptance
- Same offers under fragmented/coalesced reads yield same version/features/limits and identical state.
- Empty supported intersection and absent required flag cause terminal refusal before dispatch.
- Optional missing adapter is omitted; local unsupported TLS is not interpreted as permission for plaintext.
- Receiving Request before a successful identity binding yields no operation, write or receipt.


Selection for the first admitted profile is the highest lexicographic registered (major, minor) mutually supported under both advertised intervals and local policy, excluding unqualified profiles. Feature selection must honor both peers' required sets rather than treating all features as optional; unknown required features refuse, optional unknown features do not activate. Do not derive authorization from negotiated support. Freeze canonical Hello/Chosen evidence on this connection; protected transports additionally prove they are bound to the intended peer. Repeated Hello, midstream renegotiation and 0-RTT application operations are not supported by this edition.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L10: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: W1: Transport-neutral capability negotiation | Review section |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L10: literal candidate | Review context |
| Determinism | L21: literal candidate | Review context |
| Resource safety | L10: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Errors | L12: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Testing | L14: Acceptance | Review section |
| Acceptance criteria | L14: Acceptance | Review section |
| Traceability | L10: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-66588D5C88FD0D7DA465-1E71C31223 | 14 | evidence_group |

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
| Acceptance evidence | L15–24, Acceptance; L16: - Same offers under fragmented/coalesced reads yield same version/features/limits and identical state.; existing IDs TEST-66588D5C88FD0D7DA465-1E71C31223 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

The independently proposed W1-INERT0 typed fixture selection proves only the existing whole-bundle compatibility rule using immutable synthetic inputs, one row per ordered test version and opaque test feature keys. No on-wire Hello/Chosen registry interpretation, real capability availability, profile declaration or authentication result. The selection result is a borrowed candidate row with effective payload cap; no negotiated session. Registry and granted scan/validation details and independent golden examples are in the W1 qualification contract. Full W1 session/transport/typed registry concerns remain held.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [187-w1-independent-qualification.md](187-w1-independent-qualification.md) · [negotiation.contract.md](../../crates/samueldb-protocol/src/negotiation.contract.md) · [version.contract.md](../../crates/samueldb-protocol/src/version.contract.md).

**REQ-66588D5C88FD0D7DA465-R194-01.** Inert selection MUST not be used as a substitute for actual approved transport/profile capability registry or connection-local negotiation receipt.

**TEST-66588D5C88FD0D7DA465-R194-01 (NotRun; verifies REQ-66588D5C88FD0D7DA465-R194-01).** WI-04,07: expected whole fixture row does not produce Chosen bytes, auth token or ready connection; actual W1 negotiation remains unqualified.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
