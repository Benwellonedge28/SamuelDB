---
document_id: "SDB-DOC-DF59A90D2C15961AC807"
title: "Workspace coverage, remaining gates, and first implementation handoff"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/84-workspace-coverage-and-handoff"
contract_level: 3
design_path: "docs/implementation/84-workspace-coverage-and-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F17","F19","F45","F46","F49","F51","F54","F55","F57","F60","F64","F75","F79"]
prior_document_sha256: "a554c58da70af38fd0d0428bba12510ddbc1f0d2ea7691120b64f2a0dc545c76"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "feaffce1ada3da626835210d873463a60d41b77d3c28136a3f6298fe0b2ee675"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Workspace coverage, remaining gates, and first implementation handoff

**Revision 088:** [Complete file-level handoff](419-r088-complete-file-implementation-handoff.md) accounts for all planned source companions while keeping runtime and master depth evidence distinct.

**Revision 050:** [Scoped design refinement](343-r050-file-contract-readiness-gate.md); this takes precedence for its named first profiles only.

**Revision 021:** [SQL0](97-sql0-dialect-and-entry.md) specifies the first optional read-only single-relation SQL adapter; the default typed D1C profile and broader F17 release gates are unchanged.

**Revision 020:** [H1 target restore](95-d1c-h1-exact-target-restore.md) now specifies read-only WAL replay up to an exact terminal after the B1 checkpoint. General wall-clock PITR, protected shipping and writable historical promotion remain outside this design.

**Revision 018:** [G1-V API](85-g1v-embedded-api-and-snapshots.md) and [acceptance vectors](88-g1v-acceptance-and-release-order.md) expand slice A into concrete operations, data, faults and outcomes.

**Revision 017 · design review, not runtime readiness.** The [crosswalk](82-feature-to-file-crosswalk.md) links all 82 registered features to concrete planned files. An evidence anchor identifies where to add/run an assertion; it does **not** assert that the feature has a dedicated suite, source implementation, qualified provider, or proof. Several broad features deliberately use existing interfaces before their later implementation modules are approved.

## Work that can be taken first

| Slice | Required order and handoff | First evidence |
|---|---|---|
| A · exact volatile core | Gate Safe Rust build/target inventory first. Implement scoped handle and resource admission, canonical exact values and typed reference operations with no durable semantics. Use host injection; adopt composition only if a second host needs shared negotiation. | Scope refusal, canceled budget release, exact integer/decimal/rational points; explicit Volatile outcome. |
| B · local typed persistence | Implement D1 physical framing + barriers and D1C catalog/rows/coordinator against independent vectors, then recover coherent snapshots and classify terminal outcomes. Use single writer, typed APIs and synthetic data first. | Candidate file and semantic vectors; known/unknown outcomes under controlled cuts; no Ready when required physical or semantic evidence is invalid. |
| C · backup and verification | After B, capture a verified D1C cut, generate/validate B1, and restore in isolation twice. Treat promotion as a separate qualified authority transfer. | Same exact row/catalog and eligible receipt evidence after both isolated opens. No backup promotion by checksum. |
| D · independent AP1 and migration | Use AP1 and lossless typed interchange artifacts only with separately verified source scope, type comparators and independently maintained reference decoding. Migration changes destination state through one authorized transaction. | Offline parity and authorized staging/commit with separate import verdict; protected modes, full history and directional cuts remain behind their own gates. |

## Explicit gaps and nonclaims

| Feature area | Already anchored in workspace | What still needs qualification or a follow-up design before being declared supported |
|---|---|---|
| F17 SQL; F19 PITR | Query layer and parser contracts; B1 known-checkpoint restore. | D1C is typed relational/KV without SQL. General PITR needs verified history to a named non-checkpoint cutoff; B1 doesn’t establish it. |
| F45 symbolic/AD; F46 indexes | Exact expressions, units, type and index-provider contracts. | AD execution/data contracts and bitmap/composite policy require concrete capabilities and independent numerical/result parity, not inference from generic modules. |
| F49 alternate tiers; F51 provable history | Physical segments and digests; backup integrity evidence and audit scope. | Erasure-tier reconstruction, authenticated proof root/trust and stale/fork behavior are distinct from standard object checksums. No protected or proof-complete integrity claim. |
| F54 multiple SDKs; F55 Studio; F60 alternative protocol | Public wire formats, typed client/adapters, administration and query contracts. | No native Rust FFI. Each SDK/transport needs exact compatibility and scoped retry/stream evidence. Admin commands do not qualify a GUI or each transport. |
| F57 quantum/HDL and other specialty datasets | Scientific dataset, tensor and event extension points. | No full simulator or hardware runtime is implied. Each supported representation needs a versioned semantic descriptor and valid interchange/round-trip evidence. |
| F64 AP1, F75 DR, F79 alternate memory | Proposed first-party AP1 slice and independent reference verification; separately verified B1; Safe Rust media ports. | No same-code oracle, synthetic restore as production DR, or unsupported memory/FFI bypass. Each protection/residency/region/media profile needs its own evidence. |

## Intake when a gap becomes its own work item

Open the feature dossier and identify which newer profile narrows it. State what existing file owns the authoritative decision; reference its neighboring files and the accepted dependency direction. Revise an existing file contract if its boundary remains coherent. If genuinely new behavior needs a file, add the exact source path and sibling contract to the overlay, inventory, architecture and crosswalk before implementation. State the smallest profile, explicit non-support, deterministic acceptance case, resource limits and failure result. Evidence only becomes a release claim after the gate’s actual checks have passed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L37: literal candidate | Review context |
| Ownership | L37: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L37: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Workspace coverage, remaining gates, and first implementation handoff | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: Workspace coverage, remaining gates, and first implementation handoff | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L37: literal candidate | Review context |
| Resource safety | L37: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L37: literal candidate | Review context |
| Observability | L37: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L37: literal candidate | Review context |
| Traceability | L1: Workspace coverage, remaining gates, and first implementation handoff | Review section |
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
