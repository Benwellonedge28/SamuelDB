---
document_id: "SDB-DOC-7724943DDE3C9FC65756"
title: "D1C target qualification dossier and acceptance gates"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 161
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/92-d1c-provider-qualification-dossier"
contract_level: 3
design_path: "docs/implementation/92-d1c-provider-qualification-dossier.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7724943DDE3C9FC65756-R159-01"]
test_ids: ["TEST-7724943DDE3C9FC65756-R159-01"]
referenced_requirement_ids: []
prior_document_sha256: "155745981cf495d2353c192ddf5aef24ef9c2556cafe883ce01ae09472da359f"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "672d72068ee6cbbd42c1ed101806c2f560a8c7ab67ae0b8de0d99168df5ed5b8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7724943DDE3C9FC65756-R159-01","test":"TEST-7724943DDE3C9FC65756-R159-01","status":"NotRun"}]
---

# D1C target qualification dossier and acceptance gates

**Revision 049:** [Scoped design refinement](330-r049-platform-qualification-contract.md); this takes precedence for its named first profiles only.

**Design only.** Use this packet to approve a specific local provider tuple, not a general filesystem brand or all machines that can compile Safe Rust. Until independently measured, the provider must report unsupported for the requested durable profile. Scope remains synthetic, not P1 protected storage, arbitrary PITR, production DR or customer workload readiness.

| Gate | Evidence required | Disable durable mode when |
|---|---|---|
| Q1 · code and path authority | Pinned toolchain and dependency closure for exact target/features; Safe Rust check; trusted private root; store/provider identity and generated paths validated; evidence that no unapproved mutator can use the admitted root. | Unsafe/FFI bypass, unqualified directory resolution, mutable runtime authority aliases or wrong target. |
| Q2 · exclusive provider | Test two independent processes and lifecycle/evidence failure. Observe live lock lifetime, stale-handle I/O, lock-file nonreplacement and new WriterID before new logical writes. Document specific model limitations (e.g. unrelated path users). | Any overlap of admitted writer or unproven draining of earlier I/O. |
| Q3 · file and namespace durability | Capture per-operation file/directory order, verified atomic slot replacement in same qualified parent, literal file identity/contents, creation chain and observed crash recovery. Test ENOSPC/short write, known pre-effect refusal and ambiguous errors separately. | File sync works but directory barrier unavailable, or new authority can become ready with unreachable required history. |
| Q4 · engine truth | Match exact fixture parser, terminal receipt, snapshot, restart, rotation and abort-only coverage against independent byte and model oracles. Run [fault matrix](91-d1c-crash-evidence-matrix.md) incl. structural success but typed failure and duplicate retry. | Tests claim durable success from readback, network delivery or model-only behavior. |
| Q5 · controlled physical qualification | Repeat scoped cases on approved synthetic media with real power interruption (not production), verify checksum, catalog/row and eligible outcome completeness; record OS/kernel/build/fs/device/cache mode and workload; compare unchanged evidence after every power restart. | Required history is lost, old authority selected silently, or proof not repeatable for the exact tuple. |
| Q6 · lifecycle after qualification | Record supported combinations, known constraints and disqualifying environment changes; record independently observed recovery duration and data outcome under named tests without blanket RPO/RTO. | Provider build, mount, storage device/cache behavior or root trust changes and no matching qualification remains. |

Record: dossier version, reviewer and date, source revision, approved provider tuple, expected fixture digests, effective resource limits, model fault configuration, exact observed versus expected outcome per cut, independently anchored known receipts, excluded faults, restore drill results and remaining blocks. Distinguish checks run on Markdown, logical model, running engine, process-failure rehearsal and hardware power loss. None substitutes for the others.

Start with [platform filesystem](../../crates/samueldb-platform/src/filesystem.contract.md) and [storage API capability](../../crates/samueldb-storage-api/src/capability.contract.md), then [native I/O](../../crates/samueldb-storage-native/src/io.contract.md), [WAL flush](../../crates/samueldb-wal/src/flush.contract.md), [checkpoint authority](../../crates/samueldb-checkpoint/src/checkpoint.contract.md) and [process crash test](../../tests/fault/process_crash.contract.md). The [design release gates](61-release-readiness-and-open-provider-gates.md) still control external capability claims. No new planned Rust paths or dependencies.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L5: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L18: literal candidate | Review context |
| Data model | L16: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L16: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: D1C target qualification dossier and acceptance gates | Review section |
| Acceptance criteria | L1: D1C target qualification dossier and acceptance gates | Review section |
| Traceability | L16: literal candidate | Review context |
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
| Acceptance evidence | L2–21, D1C target qualification dossier and acceptance gates; L6: **Design only.** Use this packet to approve a specific local provider tuple, not a general filesystem brand or all machines that can compile Safe Rust. Until independently measured, the provider must report unsupported for the requested durable profile. Scope remains synthetic, not P1 protected storage, arbitrary PITR, production DR or customer workload readiness. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-7724943DDE3C9FC65756-R159-01.** A dossier decision MUST identify its exact tuple and evidence class, leaving omitted or mismatched gates explicitly unqualified; a model pass MUST NOT substitute for host evidence.

**TEST-7724943DDE3C9FC65756-R159-01 (NotRun; verifies REQ-7724943DDE3C9FC65756-R159-01).** NotRun: Give a model pass and process-crash report for tuple A and a request under tuple B with only mount class changed. Reject qualification and report the missing relevant observations, not a failed model.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

### Corrected ID1 pinned design toolchain
Rust 1.89.0 was only the minimum availability of safe File::try_lock, not compatible with the actual selected dependency's declared rust-version 1.97. For this distinct mode3 cell, select rustc 1.97.1 (8bab26f4f 2026-07-14; official 2026-07-16 patch fixes a 1.97.0 LLVM miscompilation), native x86_64-unknown-linux-gnu build host and target, SamuelDB's own edition 2021 and resolver 2 unchanged; the external crate uses edition 2024. No change to G1-V or earlier profile build basis. Verify exact runtime toolchain and locked units before execution; no compiler is installed or invoked in this review. Primary [release note](https://blog.rust-lang.org/2026/07/16/Rust-1.97.1/) and [release manifest](https://static.rust-lang.org/dist/channel-rust-1.97.1.toml) document the chosen candidate.

Verified published release manifest SHA-256 03569b1886ceb5c05276b50c8431ab111de944cd6140fe1fa7d821dd8e0f29cf (matched its published checksum, no binary downloaded). x86_64 target component expected XZ archive hashes for independent future verification:

- rustc: 1.97.1 (8bab26f4f 2026-07-14); 9819d0a32d56bd339585319c80260e332779f5541fd66838ab7e016d6c814819
- cargo: 0.98.0 (c980f4866 2026-06-30); e1be5f5ff7f7f80ca506fb65770b759edbdc6d303781ed71c5de8ec8a8394779
- rust-std: 1.97.1 (8bab26f4f 2026-07-14); 1c1e704ae80126b7de34f72ea2825f7fd01736dec20732faed47374b95282fba
- rust: 1.97.1 (8bab26f4f 2026-07-14); 88f28fa9af20594179f85d6df67078dfd6fa93e2f6da5e1e9b0ac4997988ca4f
The recorded checksums are expectations from the distribution manifest; no downloaded compiler, linker, standard library or actual provider observation is asserted. Q1 must verify actual tools and selected graph, Q2–Q6 remain independent.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [platform.contract.md](../../crates/samueldb-platform/src/platform.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
