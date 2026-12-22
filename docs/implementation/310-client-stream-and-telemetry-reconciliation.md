---
document_id: "SDB-DOC-05CF407E324F435DDF48"
title: "Client, stream and telemetry protocol reconciliation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/310-client-stream-and-telemetry-reconciliation"
contract_level: 3
design_path: "docs/implementation/310-client-stream-and-telemetry-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F24","F25","F26","F54","F60","F61"]
prior_document_sha256: "dd950dd668738ef693985415052e0e49d56013af4681406d309a2ae658432825"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9c3ef72ac179cd048822aaa076ce2497c5b45af08ff3484d8b8563625e2e6e41"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Client, stream and telemetry protocol reconciliation

**Revision 077:** [Exact-carrier projection negotiation](../../crates/samueldb-protocol/src/handshake.contract.md) and [pre-dispatch shape proof](../../crates/samueldb-server/src/request.contract.md) distinguish required type qualifiers from ignorable advisory metadata.

**Revision 054:** [Scoped design refinement](363-r054-connection-lifecycle-contract.md); applies only to the named candidate profiles.

**Candidate first profiles · F24/F25/F26/F54/F60/F61.** Controls worked seams in [CLI](295-p067-cli-machine-output.md), [REST](296-p068-rest-stream-terminal.md), [Rust lifecycle](289-p061-rust-sdk-lifecycle.md), and [observability](298-p070-observability-redaction-and-counters.md).

## Exact JSON and errors

Negotiate EXACT-JSON1 only for its bounded cases: objects with exact keys {t:"int",v:"9007199254740993"}, {t:"decimal",c:"12345",e:"-3",s:"4"} with optional independent s, {t:"ratio",n:"1",d:"3"}, and {t:"null"}. Numeric strings permit 0 or optional minus followed by a nonzero digit and digits; refuse negative zero, leading zeros, duplicate keys and bare JSON numbers in these fields. Require positive reduced rational denominators and normalized decimal coefficient/exponent. Omission represents missing only where the enclosing schema permits it, not null. Existing encodings remain separately negotiated. Unsupported exact types refuse in this subtype. Error payload nests required class/code/retry under error, with optional sibling opaque receipt. An uncertain dispatched write takes precedence over an unavailable cause (CLI 6); proven preadmission unavailability remains 4.

## Close, transfer, and terminal output

One local serialization gate orders Open→Closing and request ownership transfer to transport. Refusal before transfer is known not sent; after transfer only authoritative proof resolves uncertainty, not socket byte counts. Close retires the generation, releases admitted read leases under deadline and returns unresolved scoped references. An old pool entry cannot admit another request.

Each REST record has required kind=open/data/end. End(ok) becomes completed only after clean HTTP message completion within a bounded terminal drain. A following record, reset, or missing end means incomplete. Check current policy before releasing the terminal, even for zero rows. An authorized typed terminal error never means successful partial data. Fixture: open→data(1)→end(ok,1)→data(2) is incomplete; zero-row terminal after revocation cannot succeed.

## Metric registry

Count terminal attempts exactly once with outcome ok/error/cancelled/unknown. Count unexpected transport losses, not planned closes. Count rejected metric/log/trace records in a reserved nonrecursive instrument. Duration buckets are cumulative at 1, 5, 25, 100, 500, 1000 and 5000 ms, then infinity; expose seconds. Only qualified profile labels or other may be emitted. Two 100 ms attempts appear in the 0.1s cumulative bucket, not 0.025s. Wider typed JSON and operational metrics still need review.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L15: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L17: literal candidate | Review context |
| Errors | L9: Exact JSON and errors | Review section |
| Recovery | L11: literal candidate | Review context |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L19: Metric registry | Review section |
| Testing | L17: literal candidate | Review context |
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
