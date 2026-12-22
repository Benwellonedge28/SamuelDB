---
document_id: "SDB-DOC-31E23D2D71F81EBF7627"
title: "Profiles, defaults and effective configuration"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/01-profiles-and-defaults"
contract_level: 3
design_path: "docs/implementation/01-profiles-and-defaults.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-31E23D2D71F81EBF7627-R194-01"]
test_ids: ["TEST-31E23D2D71F81EBF7627-R194-01"]
referenced_requirement_ids: []
prior_document_sha256: "89f0f209693b5d47fb60d35b842d996f341ae4c1155ab5e54f895b327d78c29c"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4f63a94d6447639820dea8c123f30464d1a6d6fa4ba807c0ebf5c870e2447086"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-31E23D2D71F81EBF7627-R194-01","test":"TEST-31E23D2D71F81EBF7627-R194-01","status":"NotRun"}]
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
---

# Profiles, defaults and effective configuration

**Revision 054:** [Scoped design refinement](367-r054-config-and-readiness-contract.md); applies only to the named candidate profiles.

**Revision 050:** [Scoped design refinement](342-r050-deployment-profile-transitions.md); this takes precedence for its named first profiles only.
**Authority:** core, config, resource, registry. **Gates:** G0/G1; apply to every later feature. Values here are shipped policy defaults, injectable and bounded by a host's actual capabilities; they do not define numeric magnitude, count of users, or product size.

| Field | embedded-dev | standalone-dev | Production admission |
|---|---|---|---|
| network listener | none | loopback only, random ephemeral port allowed from test harness | explicit bind and TLS credential; refuse startup if omitted |
| transaction isolation | Serializable | Serializable | no implicit weaker downgrade; Snapshot may be explicitly requested |
| durability | native-durable only on qualified provider; tests may request volatile reference | native-durable | explicit certified provider evidence; volatile is unsupported for verified production |
| concurrent writes | one committing coordinator per store | one per store | no additional authority from provider selection |
| budget: data memory / active operation | 64 MiB / 16 MiB | 256 MiB / 32 MiB | explicit measured profile; lower effective values permitted before admission and reported |
| max encoded request / frame payload | 8 MiB / 1 MiB | 16 MiB / 1 MiB | negotiated; large logical values use chunks, not a precision cap |
| background maintenance | off unless explicitly scheduled in test | bounded, no edits beyond compaction/checkpoint | resource and retention plan first |
| open read transaction age | 30 s | 60 s | override using approved capacity/retention policy; cancellation returns Expired |
| idempotency retention | 24 h from committed/aborted outcome | 24 h | choose based on documented retry horizon; old keys are never implicitly new |
| key/plaintext profile | development-only plaintext with explicit acknowledgement; no real records | synthetic only; test custodian | no protected tenant without encrypted data and qualified keys |
| integrations, telemetry, extensions | all off | local redacted logs; extensions off | opt-in scoped privileges; no mandatory external call |

Parse configuration as typed TOML or structured builder; reject duplicate, unknown critical and malformed fields instead of guessing. Precedence: compiled supported profile → approved deployment config → explicit per-session restrictions → per-operation requests. Later scopes may only narrow privilege, retention grants and resource envelope; greater resources need an approved admission policy. Record redacted effective configuration, source layer per field, policy epoch and allowed overrides. Document bounded integer conversions at process edges.

## Budget contract
Use multidimensional reservations for memory, read/write bytes, buffered rows, CPU work units, nested decoding, spill bytes, wall duration and retained bytes. Reserve against parent+child atomically; charge actual, refund on scope drop/cancel, and do not let background maintenance hold client grants. Defaults apply at admission; operator can change future admissions atomically by epoch. Define hard architectural bounds explicitly (F1 u32 frame, physical file size, ordinal exhaustion) and safe representation errors. Oversized expansion routes to allowed streaming/chunked contexts or returns ResourceExhausted.

## Required cases
Open empty typed profile, duplicate field error, unsupported durable medium, external bind without TLS, lowered host budget shown before starting, child budgets cannot double spend, quota expires under cancellation and disk-full never returns success. Config changes during a transaction keep its pinned resource contract or terminate explicitly with no committed side effects before decision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L25: literal candidate | Review context |
| Ownership | L6: literal candidate | Review context |
| Does not own | L28: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L28: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L22: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L6: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L24: Budget contract | Review section |
| Security | L25: literal candidate | Review context |
| Errors | L22: literal candidate | Review context |
| Recovery | L25: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L22: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L22: literal candidate | Review context |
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


## Revision 194 — Scoped design closure

### Narrow projection of the embedded-dev budget table

Standalone CFG0-BUDGET-INSPECT uses solely existing embedded-dev data-memory 64 MiB and active-operation 16 MiB defaults. Registry CFG0BudgetR1 is local fixture registry for these two typed byte-count fields (67108864 and 16777216). No public deployment registry code, no other default, no validation of complete embedded-dev profile. Explicit zero denotes disabled requested budget; omission inherits. The fixture allows only narrowing deployment/session/operation values and independent hypothetical host caps; wider approved deployment policy remains outside cell. Host caps lower fields, but never prove actual capacity or activate provider. Active-operation <= data-memory must hold after each phase; no implicit editing of another field. Exact algorithm, private type labels, error precedence and output in scoped handoff.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [367-r054-config-and-readiness-contract.md](367-r054-config-and-readiness-contract.md) · [config.md](crates/config.md) · [defaults.contract.md](../../crates/samueldb-config/src/defaults.contract.md).

**REQ-31E23D2D71F81EBF7627-R194-01.** Registry MUST preserve exact embedded-dev defaults without substitution of another profile or revision.

**TEST-31E23D2D71F81EBF7627-R194-01 (NotRun; verifies REQ-31E23D2D71F81EBF7627-R194-01).** CFG0-P01 (proposed): no overrides with exact default caps yields 67108864/16777216 Seed provenance and false host flags; u64::MAX caps also leave seeds unchanged. Unknown profile/revision refuses, not standalone-dev fallback.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
