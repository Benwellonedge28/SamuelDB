---
document_id: "SDB-DOC-0B5CA119D2BE595AA307"
title: "SamuelDB design package"
document_type: "reference-and-navigation"
schema_version: "1.0.0"
revision: 3
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/README"
contract_level: null
design_path: "docs/README.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "e1ae6fc25e170beb664c09f8f85ee55d73b786aeee6b5db044216fa0562e80a0"
source_revision: "Rev145"
coverage_status: "reference/trace; preserve role"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1c8f23907483491459cf37e787133ca32abb460875612c20d4c6ce0058efc421"
---

# SamuelDB design package

**Revision 145:** Owner-local Cargo manifest and lock contracts reconcile the planned package paths, exact crate dependency ceilings and activation gates. No Cargo manifest or source is shipped; build and runtime remain NotRun. See [root workspace contract](../Cargo.toml.contract.md) and [architecture inventory](ARCHITECTURE.md#complete-workspace-tree).

**Revision 144:** [Roadmap handoff checklists](ROADMAP.md#handoff-and-review-checklist-for-all-32-packets) adds packet-specific proof, stop conditions, and successor claims.

**Revision 143:** [Roadmap execution backlog](ROADMAP.md#execution-backlog-with-explicit-dependencies) adds 32 work packets with prerequisites, owners and exit evidence.

**Revision 142:** [Implementation roadmap](ROADMAP.md) sets the G1-V build order and evidence gates through G6. Implementation and runtime remain NotRun.

**Revision 141:** [Universal data type catalog](implementation/472-r141-universal-data-type-catalog-and-contracts.md) links 155 type-related design entries, including the complete pinned §8 crosswalk; runtime NotRun.

**Revision 140:** [Large exact-number implementation contracts](implementation/471-r140-large-exact-number-implementation-contracts.md) covers 126 planned files; runtime NotRun.

**Revision 139:** [CI/CD evidence invalidation and reopening](implementation/470-r139-cicd-evidence-invalidation-and-requalification.md) provides 128 requalification decisions; NotRun.

**Revision 138:** [CI/CD job responsibilities and handoffs](implementation/469-r138-cicd-job-responsibilities-and-handoffs.md) maps all 128 controls to their implementation owners and expected records. NotRun.

**Revision 137:** [CI/CD acceptance cases](implementation/468-r137-cicd-acceptance-cases-and-evidence.md) indexes 128 paired cases plus eight integrated checks; all NotRun.

**Revision 136:** [GitHub workflows and CI/CD contracts](implementation/467-r136-github-workflows-and-cicd-contracts.md) adds 128 deploy-disabled design requirements. Nothing has run.

**Revision 135:** [Complete implementation evidence index](implementation/466-r135-complete-implementation-evidence-index.md) lists all 669 active planned Rust paths; documentary coverage complete, runtime NotRun.

**Revision 134:** [Owner workbook coverage](implementation/465-r134-owner-workbook-coverage.md) adds 174 worksheets and lists 52 still uncovered in this pass; runtime NotRun.

**Revision 133:** [Evidence coverage and remaining work](implementation/464-r133-evidence-coverage-and-remaining-work.md) adds 147 worksheets and lists 226 still uncovered in this pass; runtime NotRun.

**Revision 132:** [Optional-profile evidence packets](implementation/463-r132-optional-profile-evidence-packets.md) add 145 per-file validation worksheets; runtime NotRun.

**Revision 131:** [First-build evidence packets](implementation/462-r131-first-build-evidence-packets.md) add 151 per-file validation worksheets; runtime NotRun.

**Revision 130:** [Complete dependency and authority register](implementation/461-r130-complete-dependency-and-authority-register.md) links all 669 active paths to their boundary checks; implementation and runtime NotRun.

**Revision 129:** [Module dependency and authority boundaries](implementation/460-r129-module-dependency-and-authority-round-four.md) adds 169 file decisions checked against planned allowlists.

**Revision 128:** [Module dependency and authority boundaries](implementation/459-r128-module-dependency-and-authority-round-three.md) adds 160 file decisions checked against planned allowlists.

**Revision 127:** [Module dependency and authority boundaries](implementation/458-r127-module-dependency-and-authority-round-two.md) adds 154 file decisions checked against planned allowlists.

**Revision 126:** [Complete release index and dependency boundaries](implementation/457-r126-complete-release-index-and-dependency-boundaries.md) covers 669 active release gates and adds 84 explicit owner/interface boundaries.

**Revision 125:** [Profile blockers and release evidence](implementation/456-r125-profile-blockers-and-release-evidence-round-four.md) adds 184 file-level release decisions without changing qualification.

**Revision 124:** [Profile blockers and release evidence](implementation/455-r124-profile-blockers-and-release-evidence-round-three.md) adds 159 file-level release decisions without changing qualification.

**Revision 123:** [Profile blockers and release evidence](implementation/454-r123-profile-blockers-and-release-evidence.md) adds 155 file-level release decisions without changing qualification.

**Revision 122:** [Master dispositions and release relevance](implementation/453-r122-master-dispositions-and-qualified-release-gates.md) assigns 69 exception dispositions and adds 126 file-level release decisions; qualification remains NotRun.

**Revision 121:** [Complete per-file source and profile register](implementation/452-r121-complete-per-file-source-and-profile-register.md) classifies all 669 active files as pinned-master or locally governed without promoting any clause.

**Revision 120:** [Pinned master clause reconciliation](implementation/451-r120-pinned-master-clause-reconciliation-round-four.md) adds concrete decisions for 133 additional source clauses and companions; no review status promotion.

**Revision 119:** [Pinned master clause reconciliation](implementation/450-r119-pinned-master-clause-reconciliation-round-three.md) adds concrete decisions for 139 additional source clauses and companions; no review status promotion.

**Revision 118:** [Pinned master clause reconciliation](implementation/449-r118-pinned-master-clause-reconciliation-round-two.md) adds concrete decisions for 142 additional source clauses and companions; no review status promotion.

**Revision 117:** [Pinned master clause reconciliation](implementation/448-r117-pinned-master-clause-reconciliation.md) adds concrete decisions for 136 source clauses and companions; no review status promotion.

**Revision 116:** [Complete failure-decision register](implementation/447-r116-complete-failure-decision-register.md) links all 669 active companions to their refusal, cleanup and retry rules. Runtime NotRun.

**Revision 115:** [Failure decisions, fourth wave](implementation/446-r115-failure-decisions-round-four.md) specifies refusal, cleanup and retry for 176 additional companions.

**Revision 114:** [Failure decisions, third wave](implementation/445-r114-failure-decisions-round-three.md) specifies refusal, cleanup and retry for 155 additional companions.

**Revision 113:** [Failure decisions, second wave](implementation/444-r113-failure-decisions-round-two.md) specifies refusal, cleanup and retry for 140 additional companions.

**Revision 112:** [Build-handoff index and failure decisions](implementation/443-r112-complete-build-handoffs-and-failure-decisions.md) covers all 669 planned active handoffs and adds 72 failure decision notes.

**Revision 111:** [Module prerequisites and build handoffs, round four](implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md) specifies ordering and stopping conditions for 170 additional contracts.

**Revision 110:** [Module prerequisites and build handoffs, round three](implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md) specifies ordering and stopping conditions for 164 additional contracts.

**Revision 109:** [Module prerequisites and build handoffs, round two](implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md) specifies ordering and stopping conditions for 155 additional contracts.

**Revision 108:** [Module prerequisites and build handoffs](implementation/439-r108-module-prerequisites-and-build-handoffs.md) specifies ordering and stopping conditions for 140 contracts.

**Revision 107:** [Complete sign-off evidence register](implementation/438-r107-complete-signoff-evidence-register.md) links exact scenario and sign-off requirements for all 669 active planned files. Runtime NotRun.

**Revision 106:** [Fourth sign-off evidence wave](implementation/437-r106-implementation-signoff-evidence-wave-four.md) specifies checks for 151 more contracts, not runtime results.

**Revision 105:** [Third sign-off evidence wave](implementation/436-r105-implementation-signoff-evidence-wave-three.md) specifies checks for 140 more contracts, not runtime results.

**Revision 104:** [Second sign-off evidence wave](implementation/435-r104-implementation-signoff-evidence-wave-two.md) specifies checks for 140 more contracts, not runtime results.

**Revision 103:** [First sign-off evidence wave](implementation/434-r103-implementation-signoff-evidence.md) specifies required proof for 120 existing contracts, all NotRun.

**Revision 102:** [End-to-end implementation schedules](implementation/433-r102-complete-end-to-end-coverage-and-first-build.md) completes all 669 active schedule mappings and adds 18 first-build evidence sections.

**Revision 101:** [End-to-end implementation schedules](implementation/432-r101-end-to-end-schedules-round-four.md) adds 150 contract cases not covered by Revisions 098–100; combined scope is 582 distinct files.

**Revision 100:** [End-to-end implementation schedules](implementation/431-r100-end-to-end-schedules-round-three.md) adds 144 contract cases not covered by Revisions 098 and 099; combined scope is 432 distinct files.

**Revision 099:** [End-to-end implementation schedules](implementation/430-r099-end-to-end-schedules-round-two.md) adds 144 contract cases not covered by Revision 098; combined scope is 288 distinct files.

**Revision 098:** [End-to-end implementation schedules](implementation/429-r098-end-to-end-implementation-schedules.md) refine 144 existing contracts across 48 scoped, ordered integration fixtures.

**Revision 097:** [Acceptance inventory](implementation/428-r097-complete-acceptance-inventory.md) closes the last 201 planned source cases: all 669 now have documented acceptance controls. None is certified from this archive.

**Revision 096:** [Third implementation acceptance round](implementation/427-r096-negative-controls-and-acceptance.md) adds 158 cards. The R094–096 rounds cover 468 distinct file companions.

**Revision 095:** [Second implementation acceptance round](implementation/426-r095-implementation-acceptance-evidence-round-two.md) adds 159 cards outside R094. The two rounds cover 310 distinct file contracts.

**Revision 094:** [Implementation acceptance cards](implementation/425-r094-implementation-acceptance-cards.md) refine 151 existing source companions with concrete success, refusal and ownership assertions.

**Revision 093:** [Complete cross-module handoff](implementation/424-r093-complete-cross-module-handoff.md) changes 132 existing companions, including the last 85 not yet paired and 47 complementary counterparts. Build and runtime qualification remain open.

**Revision 092:** [Paired admission and retirement review](implementation/423-r092-paired-admission-and-retirement-review.md) refines 140 more companions across 70 pairs; four disjoint reviews now cover 584 of 669 planned source files.

**Revision 091:** [Paired failure and release review](implementation/422-r091-paired-failure-and-release-review.md) refines 150 existing companions across 75 rules, disjoint from both prior paired passes.

**Revision 090:** [Paired interface boundary review](implementation/421-r090-paired-interface-boundary-review.md) refines 150 existing companions across 75 rules, disjoint from Revision 089. No formats or Rust mappings change.

**Revision 089:** [Paired interface review](implementation/420-r089-paired-interface-consistency-review.md) refines 144 existing companions across 72 reciprocal handoffs and corrects 13 documents with misleading ownership, proof or representation wording.

**Revision 088:** [Complete file-level handoff](implementation/419-r088-complete-file-implementation-handoff.md) expands the last 148 planned companions. Four disjoint revisions now cover all 669 planned source files; this is documentary handoff coverage, not runtime readiness.

**Revision 087:** [Portability and operations handoff](implementation/418-r087-portability-operations-implementation-handoff.md) refines 197 more file companions, for 521 distinct sources in the three implementation-handoff passes.

**Revision 086:** [Optional-profile implementation handoff](implementation/417-r086-optional-profile-implementation-handoff.md) refines 162 existing file companions with no overlap with Revision 085. The profiles remain separately gated.

**Revision 085:** [First implementation handoff](implementation/416-r085-first-implementation-handoff.md) refines 162 file contracts and identifies independent exit gates from exact types through the first volatile and synthetic durable slices. No Rust or qualification results are included.

**Revision 084:** [Master requirement audit](implementation/415-r084-master-authority-and-boundary-audit.md) adds partial design evidence for 328 previously pending clauses and refines 174 existing file companions. No Rust sources or targets added.

**Revision 083:** [Master requirement audit](implementation/414-r083-master-clause-contract-audit.md) adds partial design evidence for 369 previously pending clauses and refines 175 existing file companions. No Rust sources or targets added.

**Revision 082:** Refined 148 additional planned source companions and updated one retired interoperability trace note. Revisions 078–082 together refined 669 of 669 planned source companions without repeating paths. This is design-file coverage, not source implementation or closure of the master depth audit.

**Revision 081:** Refined 152 existing companions across canonical encoding, transactions and recovery, distributed routing, model identity, native-safe extension boundaries, ingestion and acceptance fixtures. The changed paths are disjoint from Revisions 078–080 (521 distinct companion files across the four batches). No Rust source changes.

**Revision 080:** Refined 141 existing companion contracts spanning scoped admission, public outcomes, operator workflows, catalog and schema compatibility, storage, query semantics and fixture design. The changed paths are disjoint from Revisions 078 and 079 (369 distinct companion files across those three batches). The file inventory is unchanged.

**Revision 079:** Refined 118 distinct existing companions across [adaptive trials](implementation/198-adaptive-plan-feedback-and-shadow.md), [scientific portability](implementation/27-portability-conformance-and-vectors.md), [WAL evidence](implementation/65-wal-payload-and-chain-encoding.md), [offline and CDC](implementation/390-r058-offline-settlement-contract.md), [ABAC](implementation/172-auth1-permission-and-policy-decision.md), [wire admission](implementation/186-w1-bounded-typed-frames.md) and [SDL registry](implementation/109-sdl-evolution-and-conformance.md). None was changed in Revision 078.

**Revision 078:** 110 existing companion contracts refined across geometry, scientific axes, distributed ownership, language, archive/recovery, runtime memory/cache, service lifecycle and derived export governance. No additional Rust files or implementation.

**Revision 077:** Expanded six bounded seams: [tensor reshape](implementation/255-p039-coo-sparse-tensor.md), [shard convergence](implementation/275-p028-shard-split-merge.md), [repair adoption](implementation/253-p017-replica-repair-evidence.md), [SQL set operations](implementation/98-sql0-binding-and-exact-predicates.md), [exact carrier negotiation](implementation/310-client-stream-and-telemetry-reconciliation.md), and [redacted audit proof](implementation/286-p048-signed-audit-records.md).

**Revision 076:** Refined [rank-only cosine ordering](implementation/132-sdl-v1-exact-vector-profile.md), [deadlock conversion fences](implementation/272-p025-deadlock-victim-decisions.md), and [independent backup checks](implementation/370-r055-backup-restore-depth.md).

**Revision 075:** Refined [exact-cut views](implementation/256-p040-columnar-materialized-views.md), [time-series corrections](implementation/237-p037-event-time-window-corrections.md), and [generation-bound cancellation](implementation/317-r047-query-wire-evolution.md).

**Revision 074:** Refined [recursive reachability](implementation/38-temporal-relationships-and-recursion.md), [federated completion](implementation/247-p087-federated-predicate-pushdown.md), and [historical pin reclamation](implementation/234-p014-compaction-retention-proof.md).

**Revision 073:** Refined [extension revocation](implementation/182-pure-extension-registration-and-revocation.md), [temporal joins](implementation/38-temporal-relationships-and-recursion.md), and [range import proof](implementation/264-p088-import-replay-and-receipts.md).

**Revision 072:** Refined [resumable rewrap](implementation/169-p1r1-key-registry-and-rotation.md), [prepared invocation fencing](implementation/317-r047-query-wire-evolution.md), and [affine uncertainty](implementation/191-exact-measurement-unit-profiles.md).

**Revision 071:** Refined [exact numeric text and casts](implementation/308-numeric-error-and-scale-reconciliation.md), [private stream progress](implementation/128-sdl-stream2-restart-resume.md), and [stale-read topology fences](implementation/378-r056-replica-read-contract.md).

**Revision 070:** [Exact online index handoff](implementation/413-r070-online-index-deltas-and-reader-handoff.md) clarifies concurrent deltas and pinned readers.

**Revision 069:** [Client restart recovery](implementation/411-r069-sdk-recovery-journal.md) and [checkpoint evidence retirement](implementation/412-r069-checkpoint-receipt-evidence-retirement.md).

**Revision 068:** [Current OCR and embedding generations](implementation/410-r068-current-media-derivative-generations.md) specify exact replacement and publication rules.

**Revision 067:** [Restore governance barrier](implementation/409-r067-restore-governance-barrier.md) preserves suppression and holds across older backup adoption.

**Revision 066:** [Offline schema cutover](implementation/408-r066-offline-schema-cutover.md) distinguishes immutable receipt resolution from new writes.

**Revision 065:** [Exact parallel equijoins](implementation/406-r065-native-parallel-equijoin.md) and [catalog/receipt recovery cross-checks](implementation/407-r065-d1c-catalog-receipt-reconciliation.md).

**Revision 064:** [Protected native sort spill and sealed results](implementation/405-r064-protected-parallel-sort-spill.md), including cleanup verification and companion links.

**Revision 063:** [Native worker lifecycle, bounded fan-in and exact parallel reduction](implementation/404-r063-native-worker-lifecycle-and-reduction.md).

**Revision 062:** [Native concurrent-write and retry contract](implementation/403-r062-native-concurrent-writer-profile.md), with precise scoped companion refinements.

**Revision 061:** [Native concurrency](implementation/402-r061-native-engine-concurrency.md) and [durable implementation companions](implementation/75-d1c-implementation-gates.md).

**Revision 060:** [Start here for the first embedded implementation](implementation/349-r051-first-implementation-handoff.md). In-place typed interfaces, ownership rules and fixture contracts replace generic volatile-store wording where in conflict.

**Revision 059:** [Advisory tuning, exact measurement and protected adoption](implementation/396-r059-fourteenth-depth-pass.md).

**Revision 058:** [Offline replay, exact event time and change feeds](implementation/389-r058-thirteenth-depth-pass.md).

**Revision 057:** [Cross-shard transactions, movement and recovery decisions](implementation/381-r057-twelfth-depth-pass.md).

**Revision 056:** [Replication, reconciliation and read guarantees](implementation/375-r056-eleventh-depth-pass.md).

**Revision 055:** [Recovery, transfer, governance and migration decisions](implementation/369-r055-tenth-depth-pass.md).

**Revision 054:** [First server, scoped administration and model decisions](implementation/362-r054-ninth-depth-pass.md).

**Revision 053:** [Read pipeline, exact models, operator tools and sharding decisions](implementation/356-r053-eighth-depth-pass.md).

**Revision 052:** [Durable implementation handoff and additional design audit](implementation/350-r052-seventh-depth-pass.md).

**Revision 051:** [First implementation handoff and additional design audit](implementation/344-r051-sixth-depth-pass.md).

**Revision 050:** [Storage, transactions, querying, operators and deployment](implementation/336-r050-fifth-depth-pass.md).

**Revision 049:** [Compatibility, portability, models, operational and consumer contracts](implementation/328-r049-fourth-depth-pass.md).

**Revision 048:** [Query, offline, specialty type, operator, ADI and workspace decisions](implementation/321-r048-third-depth-pass.md).

**Revision 047:** [Storage, transaction, security, query, models and evidence decisions](implementation/313-r047-second-depth-pass.md).

**Revision 046:** [Master design audit and first reconciliations](implementation/307-master-depth-audit-r046.md) · [independent packaging check](implementation/312-package-reproducibility-checkpoint.md).

**Revision 045:** [Thirty-eight designs across nine lanes](implementation/306-r045-parallel-lane-handoff.md) · [100-task backlog](implementation/202-parallel-design-backlog.md).

**Revision 044:** [Eighteen designs across six lanes](implementation/267-r044-parallel-lane-handoff.md) · [100-task backlog](implementation/202-parallel-design-backlog.md).

**Revision 043:** [Eighteen designs across six lanes](implementation/248-r043-parallel-lane-handoff.md) · [100-task backlog](implementation/202-parallel-design-backlog.md).

**Revision 042:** [Eighteen designs across six lanes](implementation/229-r042-parallel-lane-handoff.md) · [100-task backlog](implementation/202-parallel-design-backlog.md).

**Revision 041:** [Six backlog tasks specified](implementation/210-r041-backlog-and-conformance-handoff.md), [100-task status register](implementation/202-parallel-design-backlog.md).

**Revision 040:** [Six workstreams and evidence](implementation/203-cross-lane-decisions-and-evidence.md) · [100 follow-on design tasks](implementation/202-parallel-design-backlog.md).

**Revision 039:** [SDL policy](implementation/176-sdl-pol1-syntax.md), [pure extension interpreter](implementation/180-pure-extension-interpreter-profile.md), [W1 capability and transport design](implementation/184-w1-capability-negotiation.md), [cross-profile authority](implementation/188-policy-extension-and-wire-authority.md) and [qualification and file map](implementation/189-parallel-profile-qualification-matrix.md).

**Revision 038:** [AUTH1 decisions](implementation/172-auth1-permission-and-policy-decision.md), [row/field enforcement](implementation/173-auth1-row-field-and-plan-obligations.md), [live revocation](implementation/174-auth1-live-revocation-and-publication.md), and [conformance and files](implementation/175-auth1-conformance-and-paths.md).

**Revision 037:** [P1R1 protected framing](implementation/168-p1r1-protected-object-format.md), [key registry and rotation](implementation/169-p1r1-key-registry-and-rotation.md), [authority and restore](implementation/170-p1r1-authority-backup-and-restore.md), [fault cases and files](implementation/171-p1r1-conformance-and-paths.md).

**Revision 036:** [Exact cross-modal search](implementation/164-sdl-mediaq1-exact-cross-modal-search.md), [ranking](implementation/165-mediaq1-exact-ranking-and-resources.md), [publication and versioning](implementation/166-mediaq1-policy-publication-and-compatibility.md), and [conformance and files](implementation/167-mediaq1-conformance-and-paths.md).

**Revision 035:** [EXTRACT1 job and authority](implementation/159-media-extract1-job-and-admission.md), [output and coordinates](implementation/160-extract1-result-envelope-and-coordinates.md), [review, correction and retention](implementation/161-extract1-review-corrections-and-retention.md), [acceptance and files](implementation/162-extract1-acceptance-and-file-plan.md), and [design completion matrix](implementation/163-design-completion-matrix.md).

**Revision 034:** [Multimodal model](implementation/153-multimodal-model-and-authority.md), [verified ingestion](implementation/154-multimodal-ingestion-and-range-integrity.md), [selectors and derived lineage](implementation/155-multimodal-selectors-and-derived-lineage.md), [SDL media reads](implementation/156-sdl-media1-authorized-asset-reads.md), [quality gates](implementation/157-multimodal-query-and-quality-gates.md) and [fixtures and paths](implementation/158-multimodal-fixtures-and-paths.md).

**Revision 033:** [SDL-TENSOR1 scientific tensor profile](implementation/149-sdl-tensor1-slice-profile.md), [exact reductions](implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md), [provenance rules](implementation/151-sdl-scientific-provenance-and-next-gates.md) and [fixtures/planned files](implementation/152-sdl-tensor1-fixtures-and-paths.md).

**Revision 032:** [SDL-SP1 local geometry queries](implementation/145-sdl-sp1-spatial-query-profile.md), [exact boundary predicates](implementation/146-sdl-sp1-predicates-order-and-absence.md), [index/CRS gates](implementation/147-sdl-sp1-index-and-coordinate-evidence.md), and [checked fixtures/planned files](implementation/148-sdl-sp1-fixtures-and-paths.md).

**Revision 031:** [SDL-TS1 time-series profile](implementation/141-sdl-ts1-time-series-profile.md), [exact buckets and totals](implementation/142-sdl-ts1-buckets-and-exact-aggregates.md), [coverage and streaming boundaries](implementation/143-sdl-ts1-coverage-and-release.md), and [fixtures and paths](implementation/144-sdl-ts1-fixtures-and-paths.md).

**Revision 030:** [document paths](implementation/136-sdl-d1-document-and-hierarchy-profile.md), [Missing/Null semantics](implementation/137-sdl-d1-path-state-and-bounds.md), [typed KV lookup](implementation/138-sdl-k1-exact-key-value-lookup.md), [expansion register](implementation/139-expansion-register-and-next-gates.md), and [fixtures and paths](implementation/140-sdl-document-kv-fixtures-and-paths.md).

**Revision 029:** [SDL-V1 exact vector search](implementation/132-sdl-v1-exact-vector-profile.md), [reference scoring](implementation/133-sdl-v1-reference-scoring-and-ranking.md), [separate approximation gates](implementation/134-sdl-vector-candidate-index-and-qualification.md), and [fixtures and file plan](implementation/135-sdl-v1-fixtures-and-paths.md).

**Revision 028:** [SDL-STREAM2 restart-safe resume](implementation/128-sdl-stream2-restart-resume.md), [C1 checkpoint bytes](implementation/129-c1-checkpoint-format-and-publication.md), [retention and recovery](implementation/130-stream2-retention-and-recovery.md) and [fixtures and paths](implementation/131-stream2-fixtures-and-paths.md). Separate from process-local STREAM1.

**Revision 027:** [SDL committed change subscriptions](implementation/124-sdl-stream1-profile.md), [before/after membership](implementation/125-sdl-stream1-change-semantics.md), [credit and resume](implementation/126-sdl-stream1-credit-resume-and-gaps.md), and [fixtures/planned files](implementation/127-sdl-stream1-fixtures-and-paths.md). No restart-resumable cursor or exactly-once delivery is implied.

**Revision 026:** [SDL-G1 one-edge graph profile](implementation/120-sdl-g1-property-graph-profile.md), [identity and access](implementation/121-sdl-g1-identity-and-policy.md), [reference execution and adapter limits](implementation/122-sdl-g1-reference-execution-and-interop.md), and [expected results and planned paths](implementation/123-sdl-g1-fixtures-and-paths.md).

**Revision 025:** [SDL-T1 historical reads](implementation/116-sdl-t1-historical-query-profile.md), [scope and snapshot binding](implementation/117-sdl-t1-authorized-snapshot-binding.md), [future bitemporal semantics](implementation/118-sdl-bitemporal-and-clock-boundary.md), and [fixtures and file plan](implementation/119-sdl-t1-fixtures-and-paths.md).

**Revision 024:** [SDL-W1 write grammar](implementation/112-sdl-w1-write-grammar-and-catalog.md), [atomic application](implementation/113-sdl-w1-atomic-bind-and-apply.md), [durable Resolve boundary](implementation/114-sdl-w1-durable-retry-and-receipts.md) and [fixtures/file plan](implementation/115-sdl-w1-acceptance-and-paths.md). Nothing in this ZIP is an implemented write engine.

**Revision 023:** [SDL native language foundation](implementation/105-sdl-foundation-and-workspace.md), [SDL-0 grammar](implementation/106-sdl0-grammar-and-type-rules.md), [shared UIR](implementation/107-sdl-universal-ir-and-authority.md), [compatibility roadmap](implementation/108-sdl-capabilities-and-adapters.md), and [planned files](implementation/111-sdl-path-overlay.md). SQL remains a peer interface.

**Revision 022:** [SQL-J1 two-table joins](implementation/101-sqlj1-dialect-and-binding.md), [reference execution](implementation/102-sqlj1-join-execution-and-order.md), [parity gates](implementation/103-sqlj1-plan-parity-and-failures.md) and [checked exact results](implementation/104-sqlj1-goldens-and-qualification.md). Optional local read-only design only.

**Revision 021:** [SQL0 read-only dialect](implementation/97-sql0-dialect-and-entry.md), [exact binding](implementation/98-sql0-binding-and-exact-predicates.md), [reference plan](implementation/99-sql0-reference-plan-and-results.md) and [acceptance fixtures](implementation/100-sql0-goldens-and-conformance.md). An optional embedded design, not full SQL or server qualification.

**Revision 020:** [H1 sealed backup history](implementation/93-d1c-h1-archive-coverage.md), [archive bytes](implementation/94-d1c-h1-binary-extent.md), [exact restore targets](implementation/95-d1c-h1-exact-target-restore.md), [checked fixtures](implementation/96-d1c-h1-fixtures-and-qualification.md). Read-only synthetic point-in-time recovery design; no writable promotion.

**Revision 019:** [D1C provider and fencing](implementation/89-d1c-safe-provider-and-fencing.md), [genesis and acknowledgement order](implementation/90-d1c-genesis-rotation-and-ack.md), [crash cases](implementation/91-d1c-crash-evidence-matrix.md) and [target qualification](implementation/92-d1c-provider-qualification-dossier.md). No native provider qualified by this edition.

**Revision 018:** [First volatile embedded profile](implementation/85-g1v-embedded-api-and-snapshots.md), [exact numeric kernels](implementation/86-g1v-exact-numeric-kernels.md), [codec/resource behavior](implementation/87-g1v-resources-errors-and-cv1.md) and [reference vectors](implementation/88-g1v-acceptance-and-release-order.md). Design only.

**Revision 017:** [Feature-to-file crosswalk](implementation/82-feature-to-file-crosswalk.md), [cross-crate authority boundaries](implementation/83-cross-crate-authority-boundaries.md), and [first implementation handoff](implementation/84-workspace-coverage-and-handoff.md). No new Rust source paths.

**Revision 016:** [Expanded architecture and workspace tree](ARCHITECTURE.md) maps all 82 registered features to crate contracts and includes individual sources, companions and other planned files. [Two proposed crates and 16 new Rust contracts](implementation/81-workspace-expansion-overlay.md) are clearly marked as design-only additions.

**Revision 015:** [Architecture and workspace map](ARCHITECTURE.md) names all proposed directories and subdirectories, explains each crate’s ownership and allowed dependency direction, and distinguishes supplied Markdown from planned code. The file-by-file registers remain unchanged.

**Revision 014:** [Verified backup cut](implementation/76-d1c-backup-cut-and-publication.md), [B1 archive bytes](implementation/77-d1c-b1-archive-byte-format.md), [isolated restore and fenced promotion](implementation/79-d1c-restore-and-promotion.md), and [golden values and fault cases](implementation/80-d1c-b1-vectors-and-release-gates.md). Synthetic D1C only; not a runtime or provider qualification.

**Revision 013:** [Typed embedded profile](implementation/70-d1c-typed-embedded-profile.md), [catalog descriptors](implementation/71-d1c-catalog-records.md), and [checked semantic fixtures](implementation/74-d1c-semantic-vectors.md). Existing D1 byte layouts remain valid; D1C is a separate candidate, unimplemented and unqualified.

**Revision 012:** [D1 durable byte format candidate](implementation/63-g2-durable-format-profile.md) and [checked golden vectors](implementation/67-g2-durable-golden-vectors.md). These are design artifacts, not an engine or release qualification.


**Revision 011:** [First durable release baseline](implementation/55-g2-implementation-baseline.md), [work slices](implementation/60-implementation-sequence-and-responsibility.md), and [test vectors](implementation/59-durable-release-fixture-matrix.md). Scope-qualified design, not implemented or tested code.


**Revision 010:** [master design clause audit](implementation/MASTER-DESIGN-TRACE.md), including all new standalone subdesigns. Keep the existing feature and Rust contract indices for implementation work.


**Revision 009:** [Safe Rust policy](implementation/52-safe-rust-and-contract-governance.md) · [531 Rust source/contract pairs](implementation/RUST-CONTRACT-INDEX.md) · [policy reconciliation](implementation/54-safe-rust-policy-reconciliation.md). This is design only; source files remain unimplemented.


**Design documents only.** Proposed specifications based on the repository at **7f3fa817**. No Rust code, build results, changes to the existing umbrella design, or GitHub operations are included.

Start with the [architecture](ARCHITECTURE.md), [requirements](REQUIREMENTS.md), [source reconciliation](design/18-coverage-and-open-decisions.md), [file-by-file register](design/19-workspace-file-plan.md) and [release gates](design/16-roadmap-compatibility.md). The current ZIP adds files only. Review 15 proposed ADRs and unresolved format, support and policy decisions before a future implementation pull request.

## Implementation handoff (Revision 008)

Start with [00-READ-FIRST](implementation/00-READ-FIRST.md) and [all 82 detailed feature specifications](implementation/features/README.md). Use the [107-item requirements trace](implementation/50-detailed-checklist-traceability.md), [cross-feature acceptance](implementation/51-cross-feature-acceptance.md), [49 crate contracts](implementation/CRATE-REGISTER.md) and [902-path blueprint](implementation/PATH-REGISTER.md). This package describes implementation; no engine code or runtime qualification is included.

## Document index

- [SamuelDB architecture](ARCHITECTURE.md)
- [Design principles](DESIGN_PRINCIPLES.md)
- [Glossary](GLOSSARY.md)
- [Normative requirement candidates](REQUIREMENTS.md)
- [Implementation roadmap (design only)](ROADMAP.md)
- [Terminology and claim policy](TERMINOLOGY.md)
- [Dependency Rules](architecture/DEPENDENCY_RULES.md)
- [Distributed Deployment](architecture/DISTRIBUTED_DEPLOYMENT.md)
- [Embedded Deployment](architecture/EMBEDDED_DEPLOYMENT.md)
- [Extensibility](architecture/EXTENSIBILITY.md)
- [Hardware Abstraction](architecture/HARDWARE_ABSTRACTION.md)
- [Layer Boundaries](architecture/LAYER_BOUNDARIES.md)
- [Server Deployment](architecture/SERVER_DEPLOYMENT.md)
- [System Overview](architecture/SYSTEM_OVERVIEW.md)
- [Conformance](correctness/CONFORMANCE.md)
- [Determinism](correctness/DETERMINISM.md)
- [Failure Model](correctness/FAILURE_MODEL.md)
- [Formal Methods](correctness/FORMAL_METHODS.md)
- [Invariants](correctness/INVARIANTS.md)
- [Document Model](data-model/DOCUMENT_MODEL.md)
- [Graph Model](data-model/GRAPH_MODEL.md)
- [Key Value Model](data-model/KEY_VALUE_MODEL.md)
- [Model Interoperability](data-model/MODEL_INTEROPERABILITY.md)
- [Relational Model](data-model/RELATIONAL_MODEL.md)
- [Scientific Model](data-model/SCIENTIFIC_MODEL.md)
- [Spatial Model](data-model/SPATIAL_MODEL.md)
- [Tensor Model](data-model/TENSOR_MODEL.md)
- [Timeseries Model](data-model/TIMESERIES_MODEL.md)
- [Universal Type System](data-model/UNIVERSAL_TYPE_SYSTEM.md)
- [Vector Model](data-model/VECTOR_MODEL.md)
- [ADR-0001: Modular native Rust workspace](decisions/ADR-0001-workspace-architecture.md)
- [ADR-0002: One commit and security authority](decisions/ADR-0002-core-boundaries.md)
- [ADR-0003: Universal registered types](decisions/ADR-0003-universal-type-system.md)
- [ADR-0004: Exact numeric core](decisions/ADR-0004-numerical-representation.md)
- [ADR-0005: Versioned canonical formats](decisions/ADR-0005-canonical-encoding.md)
- [ADR-0006: First native durable provider](decisions/ADR-0006-storage-architecture.md)
- [ADR-0007: Transaction decisions backed by WAL](decisions/ADR-0007-transaction-model.md)
- [ADR-0008: MVCC visibility with validation](decisions/ADR-0008-mvcc-design.md)
- [ADR-0009: One typed logical IR](decisions/ADR-0009-query-architecture.md)
- [ADR-0010: Derived index providers](decisions/ADR-0010-index-provider-model.md)
- [ADR-0011: Default-deny security](decisions/ADR-0011-security-architecture.md)
- [ADR-0012: Shared deployment semantics](decisions/ADR-0012-deployment-model.md)
- [ADR-0013: Quorum consensus before sharding](decisions/ADR-0013-distributed-consistency.md)
- [ADR-0014: Capability-scoped extensions](decisions/ADR-0014-extension-contracts.md)
- [ADR-0015: Independent compatibility tracks](decisions/ADR-0015-compatibility-policy.md)
- [Foundations and authority](design/01-foundations.md)
- [Universal type system, schema, catalog and models](design/02-types-catalog-models.md)
- [Arbitrary-precision numeric contract](design/03-numeric.md)
- [Canonical encoding, file formats and storage](design/04-formats-storage.md)
- [ACID transactions, WAL, MVCC, checkpoint and recovery](design/05-transactions-recovery.md)
- [Query, indexing and analytics](design/06-query-index.md)
- [Embedded, standalone, distributed and hardware profiles](design/07-deployment-platform.md)
- [Replication, sharding and multi-region coordination](design/08-distributed.md)
- [Offline synchronization, CDC, events and ingestion](design/09-sync-stream-ingestion.md)
- [Security, privacy, tenancy, governance and extensions](design/10-security-governance.md)
- [Backup, verified restore, observability and operations](design/11-backup-operations.md)
- [SDKs, transport, compatibility and extension interfaces](design/12-interfaces-extensions.md)
- [Adaptive intelligence and advanced workloads](design/13-adaptive-advanced.md)
- [Vimbai reference integration and migration](design/14-vimbai-migration.md)
- [Correctness, verification and production release criteria](design/15-quality-release.md)
- [Roadmap, interfaces and capability gates](design/16-roadmap-compatibility.md)
- [Boundary interfaces and state machines](design/17-interface-contracts.md)
- [Source baseline, coverage and decisions still open](design/18-coverage-and-open-decisions.md)
- [Workspace ownership and file register](design/19-workspace-file-plan.md)
- [Engineering conventions, dependency candidates and CI gates](design/20-engineering-and-dependencies.md)
- [Sovereign deployments, ecosystem and future profiles](design/21-products-sovereignty-and-future-profiles.md)
- [Draft canonical value profile SDB-CV1](design/22-canonical-value-profile-draft.md)
- [Draft durable file envelope SDB-F1](design/23-durable-file-envelope-draft.md)
- [Local crash/recovery and outcome matrix](design/24-crash-recovery-matrix.md)
- [Format and recovery freeze review checklist](design/25-format-freeze-review.md)
- [Research and Project reconciliation](design/26-research-and-project-reconciliation.md)
- [Schema discovery, quality and lineage](design/27-schema-quality-lineage.md)
- [Advanced numerical profiles and computational provenance](design/28-advanced-numerical-profiles.md)
- [Storage tiers, immutable chunks and alternate layouts](design/29-storage-tiers-and-large-values.md)
- [Typed query profiles and derived indexes](design/30-query-and-index-profiles.md)
- [Capability discovery, wire negotiation and error contract](design/31-wire-and-capability-profile.md)
- [Draft manifest, WAL chain and verified restore profile](design/32-manifest-and-restore-profile.md)
- [Distributed transaction, placement and consistency profiles](design/33-distributed-consistency-and-transactions.md)
- [CDC resume, resnapshot and offline conflicts](design/34-cdc-resnapshot-and-offline-conflicts.md)
- [Deterministic simulation, conformance and observable evidence](design/35-deterministic-simulation-and-conformance.md)
- [Key custody, protection profiles and data lifecycle](design/36-key-custody-and-data-lifecycle.md)
- [SamuelDB Studio, workbenches and developer tooling](design/37-studio-and-developer-tooling.md)
- [Data profiles for future computing environments](design/38-future-computing-profiles.md)
- [Implementation freeze and requirements traceability](design/39-release-readiness-traceability.md)
- [Database provider selection and benchmark design](design/40-provider-selection-and-benchmark-plan.md)
- [Transaction profiles, scheduling and nested scopes](design/41-transaction-profiles-and-scheduling.md)
- [Examples](developer/EXAMPLES.md)
- [Extension Api](developer/EXTENSION_API.md)
- [Migrations](developer/MIGRATIONS.md)
- [Rest Api](developer/REST_API.md)
- [Rust Sdk](developer/RUST_SDK.md)
- [Sql](developer/SQL.md)
- [Streaming Api](developer/STREAMING_API.md)
- [Consensus](distributed/CONSENSUS.md)
- [Consistency](distributed/CONSISTENCY.md)
- [Distributed Architecture](distributed/DISTRIBUTED_ARCHITECTURE.md)
- [Failure Recovery](distributed/FAILURE_RECOVERY.md)
- [Multi Region](distributed/MULTI_REGION.md)
- [Offline Sync](distributed/OFFLINE_SYNC.md)
- [Partitioning](distributed/PARTITIONING.md)
- [Replication](distributed/REPLICATION.md)
- [SamuelDB implementation handoff: rules of execution](implementation/00-READ-FIRST.md)
- [Profiles, defaults and effective configuration](implementation/01-profiles-and-defaults.md)
- [Core API, identity, result and retry contracts](implementation/02-core-api-identities.md)
- [F1 native store, manifest payload and chunked values](implementation/03-native-storage-protocol.md)
- [WAL, local commit, durability and recovery](implementation/04-wal-and-local-commit.md)
- [Numeric algorithms and exact conversion](implementation/05-numeric-algorithms.md)
- [Catalog, schema DDL, bitemporal identity and constraints](implementation/06-catalog-schema-and-constraints.md)
- [Query pipeline, operators, indexes and incremental view plan](implementation/07-query-runtime-and-indexes.md)
- [Feature contracts for universal data models](implementation/08-model-feature-contracts.md)
- [Principal, policy, keys and authenticated store profile](implementation/09-security-and-crypto-profile.md)
- [Wire, streaming APIs, bindings and developer tools](implementation/10-wire-sdk-and-studio.md)
- [Backup, point-in-time restore, migrations and operational commands](implementation/11-backup-migration-ops.md)
- [Replicated group, membership, relocation and distributed transactions](implementation/12-replication-and-placement.md)
- [CDC, offline operations, event ingestion and lineage](implementation/13-sync-cdc-and-ingestion.md)
- [Provider implementation profiles and authority tests](implementation/14-storage-provider-qualification.md)
- [Adaptive control, lifecycle policy and integrity proofs](implementation/15-adaptive-governance-and-integrity.md)
- [Extension registry, provider boundary and sandbox](implementation/16-extensions-foreign-interfaces.md)
- [Deployment automation, offline operation and platform qualification](implementation/17-hardware-and-deployment-automation.md)
- [Implementation order, acceptance IDs and release evidence](implementation/18-conformance-and-implementation-order.md)
- [Implementation defaults and remaining non-coding decisions](implementation/19-implementation-decisions.md)
- [Concrete physical and wire registries](implementation/20-format-and-wire-registries.md)
- [Test fixture recipes and observable proof examples](implementation/21-test-fixtures-and-scenarios.md)
- [Lossless interchange and exact type mappings](implementation/22-lossless-interchange.md)
- [Read-only federated data and source-aware queries](implementation/23-read-only-federation.md)
- [Portable, deterministic data functions](implementation/24-portable-data-functions.md)
- [Independent archive reader, portable verification and import](implementation/25-independent-archive-reader.md)
- [Universality work packages, authority and rollout](implementation/26-universality-work-packages.md)
- [Portability conformance and archive verification vectors](implementation/27-portability-conformance-and-vectors.md)
- [Branchable data, isolated simulations and reviewed merges](implementation/28-branch-snapshots-what-if.md)
- [Reproducibility receipts for queries and calculations](implementation/29-query-replay-and-evidence.md)
- [Durable jobs and explicitly compensated workflows](implementation/30-durable-workflows-and-sagas.md)
- [Versioned temporal, calendar and measurement contexts](implementation/31-temporal-and-measurement-contexts.md)
- [Incremental exact reports and live views](implementation/32-incremental-exact-views.md)
- [Governed data-sharing bundles and revocable read access](implementation/33-governed-data-sharing.md)
- [Privacy-preserving aggregate releases](implementation/34-privacy-preserving-aggregates.md)
- [Advanced capabilities: ownership, dependencies and delivery order](implementation/35-advanced-features-work-packages.md)
- [Synthetic conformance packet for seven advanced capabilities](implementation/36-advanced-feature-conformance.md)
- [Native AI data, semantic retrieval and knowledge graphs](implementation/37-native-ai-data-and-retrieval.md)
- [Dependency graphs, recursive traversal and temporal relationships](implementation/38-temporal-relationships-and-recursion.md)
- [Adaptive workloads and explainable control profiles](implementation/39-adaptive-systems-control.md)
- [Integrity scrub, safe replica repair and regional recovery](implementation/40-resilience-scrub-repair-and-dr.md)
- [Pessimistic concurrency, closed nesting and transaction audit](implementation/41-locking-nested-transactions-and-audit.md)
- [Elastic sharding, placement and distributed query](implementation/42-elastic-sharding-and-distributed-query.md)
- [Geospatial geometry, topology and qualified spatial joins](implementation/43-geospatial-topology-and-spatial-joins.md)
- [Memory-resident workloads, mapped storage and persistent-memory providers](implementation/44-memory-and-storage-media.md)
- [Event-sourced state, simulation histories and digital twins](implementation/45-event-sourcing-and-digital-twins.md)
- [Developer ecosystem profiles and deterministic documentation generation](implementation/46-developer-contracts-and-doc-generation.md)
- [Security assurance, compatibility and foundational release gates](implementation/47-security-assurance-and-foundation-gates.md)
- [Checklist audit: user-supplied universal SamuelDB capability list](implementation/48-user-capability-coverage-audit.md)
- [Coverage-audit work packages and test gates](implementation/49-audit-work-packages.md)
- [Crate authority register](implementation/CRATE-REGISTER.md)
- [Feature register: implementation entry points](implementation/FEATURE-REGISTER.md)
- [Work register for all 902 original blueprint paths](implementation/PATH-REGISTER.md)
- [Implementation contract: samueldb-adaptive](implementation/crates/adaptive.md)
- [Implementation contract: samueldb-backup](implementation/crates/backup.md)
- [Implementation contract: samueldb-catalog](implementation/crates/catalog.md)
- [Implementation contract: samueldb-cdc](implementation/crates/cdc.md)
- [Implementation contract: samueldb-checkpoint](implementation/crates/checkpoint.md)
- [Implementation contract: samueldb-cli](implementation/crates/cli.md)
- [Implementation contract: samueldb-client](implementation/crates/client.md)
- [Implementation contract: samueldb-cluster](implementation/crates/cluster.md)
- [Implementation contract: samueldb-config](implementation/crates/config.md)
- [Implementation contract: samueldb-core](implementation/crates/core.md)
- [Implementation contract: samueldb-distributed](implementation/crates/distributed.md)
- [Implementation contract: samueldb-encoding](implementation/crates/encoding.md)
- [Implementation contract: samueldb-error](implementation/crates/error.md)
- [Implementation contract: samueldb-extension-api](implementation/crates/extension-api.md)
- [Implementation contract: samueldb-governance](implementation/crates/governance.md)
- [Implementation contract: samueldb-index-api](implementation/crates/index-api.md)
- [Implementation contract: samueldb-index-btree](implementation/crates/index-btree.md)
- [Implementation contract: samueldb-index-hash](implementation/crates/index-hash.md)
- [Implementation contract: samueldb-index-inverted](implementation/crates/index-inverted.md)
- [Implementation contract: samueldb-index-spatial](implementation/crates/index-spatial.md)
- [Implementation contract: samueldb-index-vector](implementation/crates/index-vector.md)
- [Implementation contract: samueldb-ingestion](implementation/crates/ingestion.md)
- [Implementation contract: samueldb-migration](implementation/crates/migration.md)
- [Implementation contract: samueldb-model](implementation/crates/model.md)
- [Implementation contract: samueldb-mvcc](implementation/crates/mvcc.md)
- [Implementation contract: samueldb-numeric](implementation/crates/numeric.md)
- [Implementation contract: samueldb-observability](implementation/crates/observability.md)
- [Implementation contract: samueldb-platform](implementation/crates/platform.md)
- [Implementation contract: samueldb-protocol](implementation/crates/protocol.md)
- [Implementation contract: samueldb-query](implementation/crates/query.md)
- [Implementation contract: samueldb-recovery](implementation/crates/recovery.md)
- [Implementation contract: samueldb-registry](implementation/crates/registry.md)
- [Implementation contract: samueldb-replication](implementation/crates/replication.md)
- [Implementation contract: samueldb-resource](implementation/crates/resource.md)
- [Implementation contract: samueldb-schema](implementation/crates/schema.md)
- [Implementation contract: samueldb-security](implementation/crates/security.md)
- [Implementation contract: samueldb-server](implementation/crates/server.md)
- [Implementation contract: samueldb-storage-api](implementation/crates/storage-api.md)
- [Implementation contract: samueldb-storage-btree](implementation/crates/storage-btree.md)
- [Implementation contract: samueldb-storage-columnar](implementation/crates/storage-columnar.md)
- [Implementation contract: samueldb-storage-lsm](implementation/crates/storage-lsm.md)
- [Implementation contract: samueldb-storage-memory](implementation/crates/storage-memory.md)
- [Implementation contract: samueldb-storage-native](implementation/crates/storage-native.md)
- [Implementation contract: samueldb-stream](implementation/crates/stream.md)
- [Implementation contract: samueldb-sync](implementation/crates/sync.md)
- [Implementation contract: samueldb-testkit](implementation/crates/testkit.md)
- [Implementation contract: samueldb-transaction](implementation/crates/transaction.md)
- [Implementation contract: samueldb-types](implementation/crates/types.md)
- [Implementation contract: samueldb-wal](implementation/crates/wal.md)
- [Big Decimal](numerical/BIG_DECIMAL.md)
- [Big Float](numerical/BIG_FLOAT.md)
- [Big Integer](numerical/BIG_INTEGER.md)
- [Big Rational](numerical/BIG_RATIONAL.md)
- [Numerical Architecture](numerical/NUMERICAL_ARCHITECTURE.md)
- [Numerical Compatibility](numerical/NUMERICAL_COMPATIBILITY.md)
- [Numerical Conversions](numerical/NUMERICAL_CONVERSIONS.md)
- [Rounding](numerical/ROUNDING.md)
- [Symbolic Values](numerical/SYMBOLIC_VALUES.md)
- [Administration](operations/ADMINISTRATION.md)
- [Backup](operations/BACKUP.md)
- [Disaster Recovery](operations/DISASTER_RECOVERY.md)
- [Observability](operations/OBSERVABILITY.md)
- [Restore](operations/RESTORE.md)
- [Troubleshooting](operations/TROUBLESHOOTING.md)
- [Upgrades](operations/UPGRADES.md)
- [Execution](query/EXECUTION.md)
- [Logical Plan](query/LOGICAL_PLAN.md)
- [Optimization](query/OPTIMIZATION.md)
- [Query Architecture](query/QUERY_ARCHITECTURE.md)
- [Query Compatibility](query/QUERY_COMPATIBILITY.md)
- [Query Semantics](query/QUERY_SEMANTICS.md)
- [Authentication](security/AUTHENTICATION.md)
- [Authorization](security/AUTHORIZATION.md)
- [Encryption](security/ENCRYPTION.md)
- [Extension Security](security/EXTENSION_SECURITY.md)
- [Governance](security/GOVERNANCE.md)
- [Key Management](security/KEY_MANAGEMENT.md)
- [Privacy](security/PRIVACY.md)
- [Security Model](security/SECURITY_MODEL.md)
- [Tenant Isolation](security/TENANT_ISOLATION.md)
- [Canonical Encoding](storage/CANONICAL_ENCODING.md)
- [Format Compatibility](storage/FORMAT_COMPATIBILITY.md)
- [Manifest Format](storage/MANIFEST_FORMAT.md)
- [Page Format](storage/PAGE_FORMAT.md)
- [Segment Format](storage/SEGMENT_FORMAT.md)
- [Storage Architecture](storage/STORAGE_ARCHITECTURE.md)
- [Storage Lifecycle](storage/STORAGE_LIFECYCLE.md)
- [Storage Providers](storage/STORAGE_PROVIDERS.md)
- [Acid](transactions/ACID.md)
- [Checkpoints](transactions/CHECKPOINTS.md)
- [Concurrency](transactions/CONCURRENCY.md)
- [Isolation](transactions/ISOLATION.md)
- [Mvcc](transactions/MVCC.md)
- [Recovery](transactions/RECOVERY.md)
- [Transaction Model](transactions/TRANSACTION_MODEL.md)
- [Wal](transactions/WAL.md)

## Supporting design documents

- [Formal verification plan](../formal/README.md)
- [Dependency Policy](../security/DEPENDENCY_POLICY.md)
- [Sbom Policy](../security/SBOM_POLICY.md)
- [Security Testing](../security/SECURITY_TESTING.md)
- [Supply Chain](../security/SUPPLY_CHAIN.md)
- [Threat Model](../security/THREAT_MODEL.md)


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.

**Revision 146:** MSDS migration of the exact Revision 145 archive. All 1,633 original document paths preserved. See [design principles](DESIGN_PRINCIPLES.md#mukandara-software-design-standard-msds-100) for flexible coverage and D4 rules. No implementation or new repository structure.


## Revision 150 — consolidated MSDS

[MSDS 1.0.0](MSDS.md) consolidates the full owner-approved flexible design document standard. Existing project governance and requirement IDs remain valid; no independent design authority or repository restructuring is created.


**Revision 152:** All 1,395 remaining archive documents received source-backed review dispositions across six parallel lanes; 32 contain independently reconciled scoped requirement/test pairs. Earlier substantive refinements remain intact. Evidence-location gaps and owner review are open; no D4 or runtime promotion. The full MSDS is [docs/MSDS.md](MSDS.md) with no fixed topic count.
