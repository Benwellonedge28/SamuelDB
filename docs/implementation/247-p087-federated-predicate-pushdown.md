---
document_id: "SDB-DOC-EA07A6861691A6EA4CDA"
title: "P087: verified federated read pushdown"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/247-p087-federated-predicate-pushdown"
contract_level: 3
design_path: "docs/implementation/247-p087-federated-predicate-pushdown.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EA07A6861691A6EA4CDA-R197-01"]
test_ids: ["TEST-EA07A6861691A6EA4CDA-R197-01"]
referenced_requirement_ids: ["F62","P087"]
prior_document_sha256: "547c570c220d6d589739b4dd7eeea2ad562e022567ac34645ceae85473c7674e"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "69a905f8e080b1571e59d337d14453daa5e7f3c891d1ef3dd9ccea6eb288ce0c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-EA07A6861691A6EA4CDA-R197-01","test":"TEST-EA07A6861691A6EA4CDA-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun."}
---

# P087: verified federated read pushdown

**Revision 074:** [Observation transcript](../../crates/samueldb-client/src/foreign_source.contract.md) and [independent source coverage](../../crates/samueldb-query/src/federation.contract.md) qualify exact multi-source completion without a global snapshot.

**F62 candidate.** Per-operator admission certificate binds tenant, authorized connector instance, source object, exact semantic mapping and remote capability epochs, pinned remote snapshot or explicitly weaker supported consistency class, and normalized typed predicate. Remote cannot grant SamuelDB access or guarantee its own advertised semantics without qualified proof. Do not transmit confidential literal, credentials or identity without explicit approved egress applying to this operator.

For exact pushdown prove equivalent truth/error behavior (Null/Missing, collation, numeric precision, time zones, casts), coverage and snapshot. Otherwise push only a proved candidate superset, then run original typed predicate and current local row authorization on authoritative scoped candidates. No false negatives through unproved remote filtering. If only qualified unrestricted scoped scan exists, re-evaluate locally within budget; otherwise refuse. Exact read cannot downgrade to stale/partial because peer lacks snapshot. Limit pages/bytes/retries, verify end of remote stream and provider epoch before claiming complete. Mutations are unsupported; interruption proves no remote effect.

Fixtures: Null divergence blocks exact mode, lossy decimal cast not qualified, case-insensitive broad predicate only admitted if independently proved superset, connector epoch rollover invalidates certificate, denied egress sends no literal, partial scan never returns complete.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 197 — Candidate design closure

QUERY-FED1-observation-fixture: This narrow positive role is a real deterministic private typed operation on an admitted complete synthetic fixture; not mocked EnginePort, actual network, history archive, live source, provider proof, policy grant, clock, receipt or publicly authorized database result. Fixture authority freezes expected identity/type/use context independently of arrived material. Hold original input immutable until complete semantic result or refusal; use original admitted Resource-owned grant, RetainedTicket and ChargedBuffer for exact logical backing, checked host conversions only after extent admission, measured fallible allocation, prepay output/copy/scratch and exact comparison/numeric limb work. No implicit fallback, partial success, provider activation, I/O or secret disclosure. Candidate/result remains fixture-owned and local. Actual implementation, selected build graph and runtime NotRun; live authority independently held.

Positive private per-source observation assembly and exact local residual filter on complete supplied immutable ordered synthetic source page transcripts. Prior approved CLIENT-EXCHANGE0 verifies fixture cut/ordered pages only; no live connector or actual remote proof. Admit one finite explicit list of distinct required source/connector identity slots, each pinned independent observation ID/cut (independent labels, no global cut), exact semantic epoch and object/field descriptor mapping; separate fixture authorization input binds allowed outbound intent (no literal/credential/remote request actually sent), allowed fields/operation and exact expected source key inventory per static fixture. Narrow no pushdown: supplied pages model complete unrestricted eligible read under known fixture expectation, local typed mapping is identity of exact admitted Integer/Text/Bytes scalar domain, no coercion, locale normalization, approximation or joins. Each immutable page role carries exact source/observation/cut/semantic epoch, contiguous zero-based ordinal, expected predecessor and continuation edge identity as explicitly supplied fixture metadata, unique ascending source key occurrences and complete typed row field shape. Validate page0 start, checked contiguous ordinal, predecessor/next continuity and exactly one final terminal (zero-page terminal valid only when expected source inventory empty), compare complete concatenated key sequence with independently declared full fixture inventory, require all typed rows and field permissions; repeated identical replay counts once only if exact full context/ordered values match, differing or forked page rejects. Transport EOF not substitute for explicit terminal/coverage. After all required source observations fully verified and drained, evaluate original local exact same-domain scalar predicate over authorized rows using typed comparator; explicit Null yields UNKNOWN, only TRUE passes, denied/unknown eligibility fails rather than filtering out hidden values. No remote execution or actual egress. Project allowed fields, arrange output by declared immutable source-role order then ascending source typed key, preserve duplicate projection occurrences across sources, output complete per-source observation fixture evidence and independent cut labels, never a global snapshot or proof of remote completeness. Missing/expired source/epoch or unknown semantic mapping refuses whole fixture. No alternate endpoint, changed cut retry or live network, writes, leaked credentials or partial source result.

Default-off query-fed1-observation-fixture selector uses exact existing 146 normal-library paths from owner-approved QUERY-REPRO1-semantic-fixture excluding only reproducibility.rs and selects only additional Query federation.rs. Query direct normal edges unchanged catalog/types/numeric/model/transaction/security/resource/error; same inherited G1-V normal source closure, no optional neutral/parser, distributed/client/backup implementation edge, storage-memory/provider, executable host, testkit or new external/build/dev dependency. Shared exact Q0 reference source roles available internally but live Query/Transaction/EnginePort route not invoked. Existing Model/Types/Resource owner types unchanged. Exact selected source roles in scope inventory; no actual selected build claim.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [federation.contract.md](../../crates/samueldb-query/src/federation.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-query/src/lib.contract.md) · [361-r053-query-implementation-handoff.md](361-r053-query-implementation-handoff.md) · [foreign_source.contract.md](../../crates/samueldb-client/src/foreign_source.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](310-client-stream-and-telemetry-reconciliation.md) · [distributed.contract.md](../../crates/samueldb-query/src/execution/distributed.contract.md).

**REQ-EA07A6861691A6EA4CDA-R197-01.** The QUERY-FED1-observation-fixture private role MUST implement the positive exact typed algorithm and demonstrate complete scoped fixture evidence without claiming a live provider or broader authority.

**TEST-EA07A6861691A6EA4CDA-R197-01 (NotRun; verifies REQ-EA07A6861691A6EA4CDA-R197-01).** Fixture A cut a3 with keys1,2 values Text "A","a"; B cut b7 expected empty with valid zero-page final. Local exact equality Text "A" returns A key1 only, not a; result has both source observations and no global cut. Page 1 from a4, omitted B terminal, swapped predecessor, mismatched typed Text bytes or denied field fails. If B contains key1 value "A" result two distinct occurrence rows, not de-duplicated. Governing acceptance checks all semantic/custody negative controls; actual runtime NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
