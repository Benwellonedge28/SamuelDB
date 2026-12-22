---
document_id: "SDB-DOC-A804DAD2B53D3CBDEB06"
title: "SamuelDB implementation handoff: rules of execution"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/00-READ-FIRST"
contract_level: 3
design_path: "docs/implementation/00-READ-FIRST.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F84"]
prior_document_sha256: "bebeb0e7d0341bae044f5ea95ef7b57f5b55cc39bc90ba3ee49e9e3d9aea99aa"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ade347f4b84ab4822928c888469655bb4353e41cf4c6d7d2f7090b773eea388"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB implementation handoff: rules of execution

**Revision 061:** [Native concurrency decision](402-r061-native-engine-concurrency.md) · [D1C file-level implementation](75-d1c-implementation-gates.md).

**Revision 060:** Start from the [first G1-V handoff](349-r051-first-implementation-handoff.md) for the refined first-slice companion map. This is a concrete implementation specification, not source or a closed master review.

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

**Revision 038:** [AUTH1](172-auth1-permission-and-policy-decision.md) specifies the first local policy evaluation and revocation profile.

**Revision 037:** [P1R1](168-p1r1-protected-object-format.md) is a specified protected storage design profile, not a qualified storage or custody provider.

**Revision 036:** [MEDIAQ1](164-sdl-mediaq1-exact-cross-modal-search.md) specifies exact authorized search across immutable media revisions as an opt-in design profile.

**Revision 035:** Start the full-scope [completion audit](163-design-completion-matrix.md); see [EXTRACT1](159-media-extract1-job-and-admission.md) for the proposed local extraction and review profile.

**Revision 034:** F84 adds the [multimodal design](153-multimodal-model-and-authority.md) with exact media and lineage, not mandatory inference or new authority.

**Revision 033:** [SDL-TENSOR1](149-sdl-tensor1-slice-profile.md) defines bounded exact dense tensor reads and reductions, without implying sparse computation or a new runtime.

**Revision 032:** [SDL-SP1](145-sdl-sp1-spatial-query-profile.md) describes exact planar point/rectangle reads, not geography, reprojection or polygon joins.

**Revision 031:** [SDL-TS1](141-sdl-ts1-time-series-profile.md) specifies exact local snapshot buckets on a declared axis, separately from CDC and bitemporal storage.

**Revision 030:** [SDL-D1](136-sdl-d1-document-and-hierarchy-profile.md), [SDL-K1](138-sdl-k1-exact-key-value-lookup.md), and the [staged expansion register](139-expansion-register-and-next-gates.md) add read-only model-specific paths and keep broader work visible.

**Revision 029:** [SDL-V1](132-sdl-v1-exact-vector-profile.md) proposes exact nearest-neighbour queries over a separately qualified typed vector relation. No implicit approximate or inference capability.

**Revision 028:** [STREAM2](128-sdl-stream2-restart-resume.md) is the optional restart-safe acknowledgement design over qualified B1/H1 history. It neither qualifies a provider nor promises exactly-once external effects.

**Revision 027:** [SDL-STREAM1](124-sdl-stream1-profile.md) specifies subscriptions with a qualified committed source and process-local lease. Do not infer restart persistence, external actions or producer qualification.

**Revision 026:** [SDL-G1](120-sdl-g1-property-graph-profile.md) defines a bounded read-only native property graph slice. It depends on a separately qualified graph view, not implicit graph support in relational G1-V/D1C.

**Revision 025:** [SDL-T1](116-sdl-t1-historical-query-profile.md) reads verified B1/H1 cuts under current authorization. It does not enable timestamp targeting, bitemporal storage or writable restore.

**Revision 024:** optional [SDL-W1](112-sdl-w1-write-grammar-and-catalog.md) defines schema creation and guarded write blocks while retaining the existing G1-V/D1C coordinator. Default read profiles remain unchanged.

**Revision 023:** start language work at [SDL and workspace](105-sdl-foundation-and-workspace.md) and [shared UIR](107-sdl-universal-ir-and-authority.md). No existing execution profile is changed by merely adopting the design.

**Revision 022:** [SQL-J1](101-sqlj1-dialect-and-binding.md) is the optional follow-on to SQL0 for local INNER and LEFT joins. It neither changes SQL0 nor activates server SQL or cross-model joins.

**Revision 021:** after a qualified typed slice, [SQL0](97-sql0-dialect-and-entry.md) proposes an optional first read-only local SQL adapter. The default G1-V/D1C profiles remain SQL-free.

**Revision 020:** after verified B1 exact-cut backup, [H1](93-d1c-h1-archive-coverage.md) adds sealed-history recovery to an exact commit or terminal outcome. Use the [target rules](95-d1c-h1-exact-target-restore.md) and keep this scope separate from general PITR.

**Revision 019:** after G1-V, use [the safe provider contract](89-d1c-safe-provider-and-fencing.md) and [D1C authority order](90-d1c-genesis-rotation-and-ack.md) for the first durable slice. A successful reference test never qualifies an OS/device.

**Revision 018:** Start the first G1 implementation at [G1-V](85-g1v-embedded-api-and-snapshots.md) and its [acceptance plan](88-g1v-acceptance-and-release-order.md). It is an explicitly selected volatile reference, not a fallback or a durable release.

**Revision 017:** start from the [file crosswalk](82-feature-to-file-crosswalk.md) and [remaining implementation gates](84-workspace-coverage-and-handoff.md). Six file contracts now distinguish overlapping responsibilities without changing the source plan.

**Revision 016:** [Architecture](../ARCHITECTURE.md) contains the complete directory-and-file tree, the feature-to-crate map and the new crate proposals. This revision is documentation only.

**Revision 014:** Implement the exact-cut synthetic backup subset from [D1C-B1](76-d1c-backup-cut-and-publication.md). No production restore, general PITR or automatic promotion is implied.

**Revision 013:** For the typed durable vertical slice, start with [D1C profile](70-d1c-typed-embedded-profile.md), [semantic fixtures](74-d1c-semantic-vectors.md) and [handoff gates](75-d1c-implementation-gates.md). Mode 2 is distinct from the Rev012 physical fixture profile.

**Revision 012:** For byte-level implementation of the first durable synthetic profile, start with [the D1 registry](63-g2-durable-format-profile.md) and [checked fixtures](67-g2-durable-golden-vectors.md). Retain Rev011 outcome and Safe Rust rules.


**Revision 011:** Apply the [G1–G2 release baseline and precedence](55-g2-implementation-baseline.md) and [reconciliation crosswalk](62-first-release-conformance-crosswalk.md) for the first durable local profile. Safe Rust remains controlling. Other master scopes and future gates stay in the [master trace](MASTER-DESIGN-TRACE.md).


**Revision 010:** Start with [the 57-section master coverage map](MASTER-DESIGN-TRACE.md), then follow master subdesigns, feature dossiers, and the Safe Rust policy.


**Revision 009:** [Safe Rust policy](52-safe-rust-and-contract-governance.md) · [531 Rust source/contract pairs](RUST-CONTRACT-INDEX.md) · [policy reconciliation](54-safe-rust-policy-reconciliation.md). This is design only; source files remain unimplemented.


**Status: Revision 004 design baseline. No application code or runtime proof.** For implementation, these contracts are normative candidates; Revision 003 is preserved as rationale. Start with the profile in [01](01-profiles-and-defaults.md), tickets and source lookup in the [feature register](FEATURE-REGISTER.md), and file-specific authority in the [crate register](CRATE-REGISTER.md). Build the lowest unsatisfied gate, or the explicitly requested isolated capability. Do not advertise any capability until its own acceptance cases pass.

## Deterministic decisions when sources disagree
1. Never supersede the user's requirements: independent native Rust, exact arbitrary-precision numbers without an arbitrary digit ceiling, one authorization/transaction/catalog authority and explicit resource limits. No producer silently substitutes weaker behavior.
2. In this ZIP, a numbered implementation contract overrides an earlier draft only for its stated profile. CV1 remains the canonical value encoding. F1 framing remains the physical envelope; the manifest/record contract here defines its payload. Keep both old drafts as rationale, not alternative specs.
3. If requirements differ within the selected profile, honor stronger security/durability or refuse the operation with Unsupported/PolicyDenied. File-path ownership and the selected gate decide where work goes. Change a public contract only through a reviewed new ADR/ticket and add backward fixtures.
4. If a real environment choice is missing, use synthetic fixtures and the named conservative development profile. Do not ask Samuel for a default value. Do not enable production workloads, sensitive data, live access, commercial publication, rights changes or unsupported guarantees to unblock a coding task.

## An agent's exact work loop
Resolve feature ID and owner → examine specified direct prerequisites → write boundary tests from the contract → add smallest complete module path(s) → run evidence lane → record release/feature capability and compatibility. If a prerequisite is absent, implement it first or omit the advertised flag and return the documented typed error. Do not fake a success path or create empty crates for future gates. Verify against the native embedding or service entry point when available. Existing production safety gates cannot be weakened to pass a test.

## Decisions developers can make
Internal algorithm/data structure optimization, filenames for new private helpers, and measured budget scaling within approved profiles are local decisions if compatibility and observables are unchanged. Promote larger decisions with evidence through the technical review lane rather than routing ordinary implementation questions to the founder. Release-specific keys, actual tenant roles, jurisdiction, branding/legal terms and production performance commitments are input/approval from an operator or maintainer, not hardcoded facts and not conditions to writing the implementation. This ZIP is not executable acceptance and is not a PR.

## Detailed handoff documents and records

- [Profiles, defaults and effective configuration](01-profiles-and-defaults.md)
- [Core API, identity, result and retry contracts](02-core-api-identities.md)
- [F1 native store, manifest payload and chunked values](03-native-storage-protocol.md)
- [WAL, local commit, durability and recovery](04-wal-and-local-commit.md)
- [Numeric algorithms and exact conversion](05-numeric-algorithms.md)
- [Catalog, schema DDL, bitemporal identity and constraints](06-catalog-schema-and-constraints.md)
- [Query pipeline, operators, indexes and incremental view plan](07-query-runtime-and-indexes.md)
- [Feature contracts for universal data models](08-model-feature-contracts.md)
- [Principal, policy, keys and authenticated store profile](09-security-and-crypto-profile.md)
- [Wire, streaming APIs, bindings and developer tools](10-wire-sdk-and-studio.md)
- [Backup, point-in-time restore, migrations and operational commands](11-backup-migration-ops.md)
- [Replicated group, membership, relocation and distributed transactions](12-replication-and-placement.md)
- [CDC, offline operations, event ingestion and lineage](13-sync-cdc-and-ingestion.md)
- [Provider implementation profiles and authority tests](14-storage-provider-qualification.md)
- [Adaptive control, lifecycle policy and integrity proofs](15-adaptive-governance-and-integrity.md)
- [Extension registry, provider boundary and sandbox](16-extensions-foreign-interfaces.md)
- [Deployment automation, offline operation and platform qualification](17-hardware-and-deployment-automation.md)
- [Implementation order, acceptance IDs and release evidence](18-conformance-and-implementation-order.md)
- [Implementation defaults and remaining non-coding decisions](19-implementation-decisions.md)
- [Concrete physical and wire registries](20-format-and-wire-registries.md)
- [Test fixture recipes and observable proof examples](21-test-fixtures-and-scenarios.md)
- [Crate authority register](CRATE-REGISTER.md)
- [Feature register: implementation entry points](FEATURE-REGISTER.md)
- [Work register for all 902 original blueprint paths](PATH-REGISTER.md)

## Revision 005: four universality additions

Begin with the [new work packages](26-universality-work-packages.md). They add [lossless interchange](22-lossless-interchange.md), [read-only federation](23-read-only-federation.md), [portable functions](24-portable-data-functions.md) and [independent archive verification](25-independent-archive-reader.md). Use the [conformance fixtures](27-portability-conformance-and-vectors.md) for acceptance. The baseline registry and earlier implementation contracts remain in force.

## Revision 006: advanced profiles

Read [the seven new work packages](35-advanced-features-work-packages.md) and [their design acceptance cases](36-advanced-feature-conformance.md). They add optional capabilities and do not change G1–G3 implementation priority or authorize real-world activation.

## Revision 007: user coverage audit

Use the [item-by-item audit](48-user-capability-coverage-audit.md) and [work packages](49-audit-work-packages.md) for the full supplied capability list. The repository still has no engine implementation at the checked baseline. Coverage is not certification.

## Revision 008: individual detailed specifications

Open the [82-feature detailed handoff](features/README.md). Each feature has a typed boundary, implementation sequence and concrete acceptance cases. Follow cross-feature exercises before provider or release claims. The [checklist mapping](50-detailed-checklist-traceability.md) links the supplied 107 items to these dossiers.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L114: literal candidate | Review context |
| Does not own | L114: literal candidate | Review context |
| Requirements | L1: SamuelDB implementation handoff: rules of execution | Review section |
| Invariants | L114: literal candidate | Review context |
| Dependencies | L120: literal candidate | Review context |
| Data model | L115: literal candidate | Review context |
| Interfaces | L1: SamuelDB implementation handoff: rules of execution | Review section |
| Behaviour | L120: literal candidate | Review context |
| Integration | L1: SamuelDB implementation handoff: rules of execution | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L123: literal candidate | Review context |
| Determinism | L115: literal candidate | Review context |
| Resource safety | L114: literal candidate | Review context |
| Security | L114: literal candidate | Review context |
| Errors | L116: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L115: literal candidate | Review context |
| Compatibility | L115: literal candidate | Review context |
| Observability | L120: literal candidate | Review context |
| Testing | L120: literal candidate | Review context |
| Acceptance criteria | L123: literal candidate | Review context |
| Traceability | L113: Deterministic decisions when sources disagree | Review section |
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
