---
document_id: "SDB-DOC-D140B80F4A80156A3B9E"
title: "SamuelDB staged expansion register"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/139-expansion-register-and-next-gates"
contract_level: 3
design_path: "docs/implementation/139-expansion-register-and-next-gates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F83","F84"]
prior_document_sha256: "090f82675be7ee232c72776f0736660368c5afb3d1dc1d7f511b5b8aa54f8cc2"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c89aefe863695f0b247aa2719bd70f28d901ef93d651c4be8f7b758358faa340"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB staged expansion register

**Revision 059:** [Fourteenth design-depth audit](396-r059-fourteenth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Adaptive tuning handoff](401-r059-adaptive-implementation-handoff.md). Final closure gates remain open.

**Revision 058:** [Thirteenth design-depth audit](389-r058-thirteenth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Offline and CDC handoff](395-r058-offline-cdc-implementation-handoff.md). Final closure gates remain open.

**Revision 057:** [Twelfth design-depth audit](381-r057-twelfth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Cross-shard handoff](388-r057-cross-shard-implementation-handoff.md). Final closure gates remain open.

**Revision 056:** [Eleventh design-depth audit](375-r056-eleventh-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Replication handoff](380-r056-single-group-replication-handoff.md). Final closure gates remain open.

**Revision 055:** [Tenth design-depth audit](369-r055-tenth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Recovery and movement handoff](374-r055-recovery-and-movement-handoff.md). Final closure gates remain open.

**Revision 054:** [Ninth design-depth audit](362-r054-ninth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [First server handoff](368-r054-first-server-handoff.md). Final closure gates remain open.

**Revision 053:** [Eighth design-depth audit](356-r053-eighth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Read pipeline handoff](361-r053-query-implementation-handoff.md). Final closure gates remain open.

**Revision 052:** [Seventh design-depth audit](350-r052-seventh-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [Durable handoff](355-r052-durable-implementation-handoff.md). Final closure gates remain open.

**Revision 051:** [Sixth design-depth audit](344-r051-sixth-depth-pass.md) · [Current clause ledger](depth-audit/README.md) · [First slice](349-r051-first-implementation-handoff.md). Final closure gates remain open.

**Revision 050:** [Fifth design-depth audit](336-r050-fifth-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 049:** [Fourth design-depth audit](328-r049-fourth-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 048:** [Third design-depth audit](321-r048-third-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 047:** [Second design-depth audit](313-r047-second-depth-pass.md) · [Current clause ledger](depth-audit/README.md). Both final closure gates remain open.

**Revision 046:** [Master audit first pass](307-master-depth-audit-r046.md) · [per-clause status](depth-audit/README.md) · [package check](312-package-reproducibility-checkpoint.md). The two final gates remain open.

**Revision 045:** [Thirty-eight additional candidate designs](306-r045-parallel-lane-handoff.md); backlog is 98 specified and 2 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 044:** [Eighteen additional candidate designs](267-r044-parallel-lane-handoff.md); backlog is 60 specified and 40 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 043:** [Eighteen additional candidate designs](248-r043-parallel-lane-handoff.md); backlog is 42 specified and 58 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 042:** [Eighteen additional candidate designs](229-r042-parallel-lane-handoff.md); backlog is 24 specified and 76 queued. Full historical master-depth audit and runtime evidence remain separate.

**Revision 041:** [Six selected backlog tasks](210-r041-backlog-and-conformance-handoff.md) have detailed candidate designs and test contracts. Historical master dispositions remain unchanged.

**Revision 040:** [Six workstreams](203-cross-lane-decisions-and-evidence.md) specify narrow candidate profiles; [100 follow-on tasks](202-parallel-design-backlog.md) are queued, not done. Historical audit counts remain unchanged.

**Revision 039:** [SDL-POL1](176-sdl-pol1-syntax.md), [PEX1](180-pure-extension-interpreter-profile.md), and [W1](184-w1-capability-negotiation.md) advance three independently gated designs; the [integration gate](188-policy-extension-and-wire-authority.md) prevents authority leakage by composition.

**Revision 038:** [AUTH1](172-auth1-permission-and-policy-decision.md) specifies local RBAC/ABAC, masking, authorization fencing and current receipt checks. Native policy grammar, distributed authorization and extension sandbox remain separate.

**Revision 037:** [P1R1](168-p1r1-protected-object-format.md) defines protected framing, rotation and isolated archive custody. Runtime qualification and broader policy/extension/network profiles remain open.

**Revision 036:** [MEDIAQ1](164-sdl-mediaq1-exact-cross-modal-search.md) specifies authorized exact mixed retrieval. Approximate search, external processors and deployed provider qualification remain open.

**Revision 035 update:** [EXTRACT1](159-media-extract1-job-and-admission.md) specifies original-revision OCR/transcription, leases and review. Next: authorized cross-modal retrieval; then audit the remaining [coverage matrix](163-design-completion-matrix.md) by dependency.

**Revision 034 update:** [Multimodal F84](features/F84.md) covers opaque original revisions, typed extraction lineage and SDL media reads; decoder/provider and multimodal retrieval qualification remain separately gated.

**Revision 033 update:** [SDL-TENSOR1](149-sdl-tensor1-slice-profile.md) covers dense exact local tensor reads. Physical tensor providers, sparse/accelerated execution and interchange remain independently staged.

**Revision 032 update:** [SDL-SP1](145-sdl-sp1-spatial-query-profile.md) specifies exact 2D planar point/rectangle reads. Geography, typed scientific/tensor workloads and protected/distributed capabilities remain separate.

**Revision 031 update:** [SDL-TS1](141-sdl-ts1-time-series-profile.md) defines fixed event-axis buckets; future live windows and corrections remain unqualified.

**Revision 030 coordination record, design only.** Keep every feature traceable while expanding smaller, coherent tranches. [F01–F83](FEATURE-REGISTER.md), [architecture map](../ARCHITECTURE.md), [master audit](MASTER-DESIGN-TRACE.md), [feature-to-file crosswalk](82-feature-to-file-crosswalk.md) and [Rust contract inventory](RUST-CONTRACT-INDEX.md) stay authoritative. This register specifies direction and boundaries, not runtime support or a ship date.

| Lane | Most specific current designs | What still needs design or qualification |
|---|---|---|
| Safe core, types and resources | [G1-V](85-g1v-embedded-api-and-snapshots.md), [exact kernels](86-g1v-exact-numeric-kernels.md), [Safe Rust](52-safe-rust-and-contract-governance.md) | Actual dependency closure and independent runtime oracles; advanced arithmetic domains individually. |
| Durable local, backup and recovery | [D1C](70-d1c-typed-embedded-profile.md), [barriers](89-d1c-safe-provider-and-fencing.md), [B1](76-d1c-backup-cut-and-publication.md), [H1](93-d1c-h1-archive-coverage.md) | Provider qualification, protected storage, wall-clock targeting and real restore verification. |
| Languages and relational | [SDL-0](106-sdl0-grammar-and-type-rules.md), [SDL-W1](112-sdl-w1-write-grammar-and-catalog.md), [SQL0](97-sql0-dialect-and-entry.md), [SQL-J1](101-sqlj1-dialect-and-binding.md) | Broader SQL semantics/constraints, independent parity and versioned tooling. |
| Document, hierarchy and KV | [SDL-D1](136-sdl-d1-document-and-hierarchy-profile.md), [SDL-K1](138-sdl-k1-exact-key-value-lookup.md) | Document provider proof, exact schema evolution and mutations, conditional KV and iteration. |
| Graph, vector and spatial/scientific | [SDL-G1](120-sdl-g1-property-graph-profile.md), [SDL-V1](132-sdl-v1-exact-vector-profile.md), [spatial topology](43-geospatial-topology-and-spatial-joins.md) | SDL spatial ranges and predicates, scientific/tensor query modes, qualified approximate and multi-hop semantics. |
| Time and streaming | [SDL-T1](116-sdl-t1-historical-query-profile.md), [STREAM1](124-sdl-stream1-profile.md), [STREAM2](128-sdl-stream2-restart-resume.md) | Native event-time windows, corrections, bitemporal provider and durable delivery proof. |
| Protected data, tenancy and extensions | [security profile](09-security-and-crypto-profile.md), [assurance](47-security-assurance-and-foundation-gates.md), [SDL procedure gates](109-sdl-evolution-and-conformance.md) | Qualified pure-function sandbox, custody/key rotation and native policy grammar with no privilege expansion. |
| Network, adapters, distribution | [wire/SDK](10-wire-sdk-and-studio.md), [adapters](108-sdl-capabilities-and-adapters.md), [replication](12-replication-and-placement.md), [federation](23-read-only-federation.md) | Byte-level W1 capability/authorization, independent adapter parity, audited offline/global profiles and measured qualification. |

Recommended sequence: finish exact local data operators, then independently expand protected and programmable surfaces, and combine qualified primitives for network/global profiles. When a tranche lands, reconcile owner, release gate, contract pair, tree and acceptance evidence together. Do not replace an unqualified dependency with pretend output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L74: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L74: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L74: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L74: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L74: literal candidate | Review context |
| Traceability | L1: SamuelDB staged expansion register | Review section |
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
