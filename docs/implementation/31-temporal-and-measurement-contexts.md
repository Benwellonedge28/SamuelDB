---
document_id: "SDB-DOC-D1EF48E99B3FC9055AF6"
title: "Versioned temporal, calendar and measurement contexts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/31-temporal-and-measurement-contexts"
contract_level: 3
design_path: "docs/implementation/31-temporal-and-measurement-contexts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D1EF48E99B3FC9055AF6-R195-01"]
test_ids: ["TEST-D1EF48E99B3FC9055AF6-R195-01"]
referenced_requirement_ids: ["F68"]
prior_document_sha256: "5b49bb4f52f1a5d35cef991dc70d949c24fa1d4663ace9419f3fe09bc4c2145a"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8615bb008ba7f08a7230a42b789ca06b0b5ead946ae7062ad693040d89903d87"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D1EF48E99B3FC9055AF6-R195-01","test":"TEST-D1EF48E99B3FC9055AF6-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-TEMP1-overlap-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
---

# Versioned temporal, calendar and measurement contexts

**Revision 058:** [Scoped design refinement](394-r058-ingestion-time-contract.md); applies only to the named candidate profiles.
**Feature F68. Gate G6.** Time and unit data portable across locales without embedding legal or accounting judgment in the database. Extend the [numeric contract](05-numeric-algorithms.md), [catalog](06-catalog-schema-and-constraints.md) and [lossless interchange](22-lossless-interchange.md). Use [IANA Time Zone Database](https://www.iana.org/time-zones) versions and [RFC 5545](https://www.rfc-editor.org/rfc/rfc5545) recurrence concepts for explicitly qualified subsets, not a full standards compliance claim.

## Type and conversion profiles
Represent Instant in scoped signed epoch count and explicit precision; local date/time separately with Gregorian profile, IANA zone ID and rules-version reference where caller chose a zoned representation; civil date and ordinal are different types. Zoned resolution carries offset and fold when applicable. Reject ambiguous fall-back times with no explicit choice; reject spring gap by default rather than shifting to a different instant. UTC calendar conversion of leap seconds needs separately approved model; v1 rejects :60 rather than guess. Preserve source precision and chronology in export and digest. Business/fiscal calendars are versioned user/operator rule sets, no hardcoded start/holiday by territory. Associate weekend, holidays and closures with explicit data source, revision, effective range and scope. Any calculation that needs future unknown holidays returns IncompleteRules or uses an explicitly labeled forecast policy.

Store attached measurement as exact quantity/context, dimension vector, unit registry key and revision, plus uncertainty interval and calibration/source provenance if required. Do not map unit by display symbol; convert only a known dimension. Scalars use rational multipliers exactly; affine temperature conversions require named point-vs-difference semantics. Storage does not fold representation into ambient locale. Reference prices/rates are timestamped observations with source, currency pair/unit, effective vs observed time, expiry and approval quality, not implicit exchange policy. Never assume rate equals one for unknown currency pairs. Consumers such as Vimbai own exchange selection/accounting decisions; SamuelDB stores typed observations and exact conversion when explicitly called with a chosen rate.

## Operations and evidence
ResolveCivil, ConvertUnit, EnumerateRecurrence, CheckCalendarDay, QueryReferenceObservation. Records carry evaluator version and stable context IDs with authorization and bounded expansions. A recurring schedule uses rule/test version, interval semantics and immutable occurrence ID (local/civil rule and resolved instant verified). Window endpoint standard half-open. Re-evaluation under a new rules version is a new plan with comparison and does not change a committed occurrence or stored proof.

**Acceptance A-68:** repeated civil 01:30 in fall DST differs by fold, gap rejects, old timezone and holiday rule evaluate identically after a new rules installation, custom fiscal calendar is explicit, Celsius point vs difference conversion remains correct under exact context, unknown unit/rate rejects, and typed time/rational uncertainty survives AP1 round trip.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: Operations and evidence | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L1: Versioned temporal, calendar and measurement contexts | Review section |
| Observability | L11: Operations and evidence | Review section |
| Testing | L11: Operations and evidence | Review section |
| Acceptance criteria | L11: Operations and evidence | Review section |
| Traceability | L7: literal candidate | Review context |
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


## Revision 195 — Candidate design closure

Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Pure versioned half-open interval intersection on fully supplied, exact Integer tick endpoints in the same explicitly declared axis context/version. Three already supplied inert version descriptors (edge and source/target endpoint) and one requested interval, all tagged with matching supplied fixture recorded-cut identity. Require endpoint identity matches edge linkage, each interval start<end (nonempty), exact same axis, and complete supplied interval facts; no actual history lookup, owner receipt, timezone or calendar semantics. Intersection lo=max(all starts), hi=min(all ends), output version-bound Overlap [lo,hi) iff lo<hi else known Disjoint for these supplied intervals only. No global historical coverage result from disjoint sample. Re-check all input context before arithmetic, preserve effective and recorded dimensions distinctly. Positive proof does not authorize mutation/continuous endpoint coverage or infer presence of absent versions. If any source version absent/uncertain or recorded basis mismatch, explicitly refuse (not Disjoint).

Existing G1-V native Model thirteen library roles and 73 exact transitive dependency roles from approved SDL-K1-local retained. Add only the selected Model source positions temporal_relationship.rs under separate default-off model-temp1-overlap-pure selector. Model normal edges types/schema/catalog/core/error unchanged; original G1-V dependency profiles only, no new package, target, dev/build edge, direct numeric, Query/Transaction/provider/storage. No other optional model branch activated. Exact role list in scope register; actual resolved build NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [temporal_relationship.contract.md](../../crates/samueldb-model/src/temporal_relationship.contract.md).

**REQ-D1EF48E99B3FC9055AF6-R195-01.** The MODEL-TEMP1-overlap-pure scope MUST implement the exact positive fixture algorithm, preserve typed context and expose no unqualified database or mutation result.

**TEST-D1EF48E99B3FC9055AF6-R195-01 (NotRun; verifies REQ-D1EF48E99B3FC9055AF6-R195-01).** Edge [1,8), left [2,6), right [4,9), query [0,10) -> [4,6) under exact same fixture cut. Replace left by [2,4): Disjoint, not point interval. Different recorded basis or unknown endpoint -> refusal, not Disjoint. Governing acceptance compares complete typed artifact and all authority/resource negatives; actual tests NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-TEMP1-overlap-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
