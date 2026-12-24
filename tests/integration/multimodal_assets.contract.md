---
document_id: "SDB-DOC-26EB2109FD51B25FD8F1"
title: "Contract: tests/integration/multimodal_assets.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/multimodal_assets.rs"
contract_level: 5
design_path: "tests/integration/multimodal_assets.contract.md"
implementation_path: "tests/integration/multimodal_assets.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-26EB2109FD51B25FD8F1-R154-01","REQ-26EB2109FD51B25FD8F1-R154-02","REQ-26EB2109FD51B25FD8F1-R193-01","REQ-26EB2109FD51B25FD8F1-R196-01","REQ-26EB2109FD51B25FD8F1-R197-01"]
test_ids: ["TEST-26EB2109FD51B25FD8F1-02D1EC4D60","TEST-26EB2109FD51B25FD8F1-0DE88809FB","TEST-26EB2109FD51B25FD8F1-R154-01","TEST-26EB2109FD51B25FD8F1-R154-02","TEST-26EB2109FD51B25FD8F1-R193-01","TEST-26EB2109FD51B25FD8F1-R196-01","TEST-26EB2109FD51B25FD8F1-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "e8375eb8c0a870ded76e28db8e1640f4d77f26b77d002e281cd25091649cf4ac"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dd212066dff0cd2dad75a06b9428214cf4bdf401ecde7313f2f7187252a8a75c"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-26EB2109FD51B25FD8F1-0DE88809FB"],"verification":["TEST-26EB2109FD51B25FD8F1-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-26EB2109FD51B25FD8F1-R154-01","test":"TEST-26EB2109FD51B25FD8F1-R154-01","status":"NotRun"},{"requirement":"REQ-26EB2109FD51B25FD8F1-R154-02","test":"TEST-26EB2109FD51B25FD8F1-R154-02","status":"NotRun"},{"requirement":"REQ-26EB2109FD51B25FD8F1-R193-01","test":"TEST-26EB2109FD51B25FD8F1-R193-01","status":"NotRun"},{"requirement":"REQ-26EB2109FD51B25FD8F1-R196-01","test":"TEST-26EB2109FD51B25FD8F1-R196-01","status":"NotRun"},{"requirement":"REQ-26EB2109FD51B25FD8F1-R197-01","test":"TEST-26EB2109FD51B25FD8F1-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified multimodal asset owner, policy and recovery/restore."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"broader asset publication, payload read and processor qualification held."}
approved_design_scopes: ["VERIFY-MULTIMODAL_ASSETS: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/multimodal_assets.rs

**Proposed Safe Rust source; not implemented.** Owner: testkit. [Multimodal model](../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Verify synthetic immutable revisions, selector geometry/time, byte evidence and authorization across stage, publish, read and restore.

## Required acceptance
Cross-scope duplicate does not leak, stale extraction remains bound, and restore invokes no new processor.

## Independent integration oracles (R082)

Publish byte-distinct R1 and R2. Keep annotation exact to R1; same selector coordinates on R2 cannot satisfy its lineage. Restore independently of processor execution with a spy that must observe zero calls, and compare revision IDs and verified bytes.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Store two immutable assets with identical original bytes in disjoint tenants, then publish a distinct revision in first tenant. First tenant can read its admitted old revision under original binding; second cannot use raw hash or first tenant's ID to reveal prior existence. Compare forbidden and actually absent cross-scope read observations under same policy and measure zero unauthorized metadata/data release; report retention pins and zero model calls.

## Paired interface R091 · L09

[Integration rule L09](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l09) · [Counterpart](../../tests/integration/multimodal_qualification.contract.md).

L09 lineage half: admit identical authorized byte payloads for distinct exact revisions where qualified, only R1 has derivative. R2 original read can succeed while its derivative slot remains Missing, never borrowing R1 evidence or calling processor. Compare exact revision/slot identity to the qualification fixture.

## Implementation acceptance R097-TESTS-10

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D10 positive: immutable revision R1 includes two exact authorized representations with distinct source/derived roles, and R2 has separately admitted original bytes. Negative an R1 derivative cannot substitute for missing R2 approved derivative despite equal media type or length. Record exact revision/selector, scoped custody and zero processor dispatch from read; drain any cancelled private stream before releasing pin.

## End-to-end schedule R098-V07-1

[Implementation schedule V07](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v07) · [Step 2](../../tests/integration/media_extraction.contract.md#end-to-end-schedule-r098-v07-2) · [Step 3](../../tests/integration/media_search.contract.md#end-to-end-schedule-r098-v07-3). Documentary acceptance only; not executed.

V07 fixture/setup: asset R1 and R2 immutable and independently registered, exactly one authorized OCR slot for R1 with text cat under reviewed provenance. Source bytes are synthetic; R2 original can be authorized, R2 derivative is absent. Freeze collection membership and distinct current/historic read scopes before evaluating processor or search.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V07-1 retain unique immutable R1/R2 identities, independently expected R1-only OCR slot lineage and exact current/history collection scope under the same provider target. R2 cannot acquire derived cat through bytes/provenance from R1; original R2 read and OCR remain separate. Without independently verified slot or processor-call witness, mark Incomplete rather than assuming no unauthorized invocation.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require immutable descriptor/source ownership from samueldb-model/src/media/revision.rs and independently admitted byte-read path from samueldb-query/src/execution/media_read.rs. Construct synthetic independent original/derived variants and review state before query/restore sequence; extraction and archive suites consume exact revision and approved custody as separate evidence. Missing selector lineage or current rights observer leaves variant unqualified, not inherited from same bytes.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R098-V07-1: original read of R2 may succeed without approved derived slot, which stays absent; substituting R1's identical label/bytes at reached evaluation is Fail. Missing immutable identity, representation/adoption lineage or qualified receiver witness is Incomplete. Preserve separate synthetic revision/custody evidence, clean only owned derived stages, and rerun with independently pinned current authorized collection roles.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/153-multimodal-model-and-authority.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Treat revision/representation identities, original-byte evidence and trusted selector descriptors independently from shared raw content digest. Same synthetic bytes in two revisions must not transfer approved annotation or derivative provenance; an entitled original read may succeed while missing an authorized derived slot. Validate restore against exact artifact lineage with zero automatic processor calls, and evaluate retained historical material under current governing scope.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later admitted immutable asset/revision/delivery profile. Model authority must independently verify exact bytes, role-specific lineage, authorized target and admitted read/restore envelope. Matching bytes do not justify derived-slot substitution; unproved lineage or custody leaves scoped content unavailable. Requalify selector interpretation/profile or object/provider/target custody changes; no processor invocation as fallback from base catalog or asset reads.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Bind exact synthetic bytes and immutable asset/revision through samueldb-model/src/media/revision.rs, using governed reads via samueldb-query/src/execution/media_read.rs. Test cannot resolve a derivative from original bytes, reattach annotation to same-sized sibling, or obtain provider plaintext outside authorization. Missing lineage, custody or current scope refuses that slot/read and keeps processing disabled.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ16 revision worksheet: immutable R1 has authorized original and OCR slot; byte-identical R2 original lacks approved OCR. Independent oracle expects authorized original R2 reading not to supply R1 derivative, no model/processor invocation on read and exact revision identity on historical authorized path. Record custody, source digest, selected slot and scoped release counters without real contents. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R129 | Review section |
| Requirements | L13: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R111 | Review section |
| Data model | L31: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L49: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/multimodal_assets.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L31: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R115 | Review section |
| Recovery | L51: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R125 | Review section |
| Observability | L39: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Contract: tests/integration/multimodal_assets.rs | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-26EB2109FD51B25FD8F1-02D1EC4D60 | 39 | evidence_group |
| TEST-26EB2109FD51B25FD8F1-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Store two immutable assets with identical original bytes in disjoint tenants, then publish a distinct revision in first tenant. First tenant can read its admitted old revision under original binding; second cannot use raw hash or first tenant's ID to reveal prior existence. Compare forbidden and actually absent cross-scope read observations under same policy and measure zero unauthorized metadata/data release; report retention pins and zero model calls. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R129; L74: Bind exact synthetic bytes and immutable asset/revision through samueldb-model/src/media/revision.rs, using governed reads via samueldb-query/src/execution/media_read.rs. Test cannot resolve a derivative from original bytes, reattach annotation to same-sized sibling, or obtain provider plaintext outside authorization. Missing lineage, custody or current scope refuses that slot/read and keeps processing disabled.; existing IDs TEST-26EB2109FD51B25FD8F1-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R115; L56: R098-V07-1: original read of R2 may succeed without approved derived slot, which stays absent; substituting R1's identical label/bytes at reached evaluation is Fail. Missing immutable identity, representation/adoption lineage or qualified receiver witness is Incomplete. Preserve separate synthetic revision/custody evidence, clean only owned derived stages, and rerun with independently pinned current authorized collection roles. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: VQ16 revision worksheet: immutable R1 has authorized original and OCR slot; byte-identical R2 original lacks approved OCR. Independent oracle expects authorized original R2 reading not to supply R1 derivative, no model/processor invocation on read and exact revision identity on historical authorized path. Record custody, source digest, selected slot and scoped release counters without real contents. NotRun.; existing IDs TEST-26EB2109FD51B25FD8F1-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Multimodal asset harness checks exact artifact versions, lineage-bound annotation and restore without producer execution.

Controlling and related design paths: [153-multimodal-model-and-authority.md](../../docs/implementation/153-multimodal-model-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-26EB2109FD51B25FD8F1-R154-01.** Annotation tied to immutable R1 MUST NOT be silently rebound to R2 merely by equal selector coordinates.

**TEST-26EB2109FD51B25FD8F1-R154-01 (NotRun; verifies REQ-26EB2109FD51B25FD8F1-R154-01).** NotRun: Publish byte-distinct R1 and R2, annotation selector [2,4) on R1; query for R2 annotation and assert no R1-derived publication under R2.

**REQ-26EB2109FD51B25FD8F1-R154-02.** Restore MUST verify retained artifact evidence without invoking extraction or reconstruction side effects.

**TEST-26EB2109FD51B25FD8F1-R154-02 (NotRun; verifies REQ-26EB2109FD51B25FD8F1-R154-02).** NotRun: Restore exact eligible R1 from held archive with processor spy; assert revision identity matches, invocation count zero and R2 not substituted.

### Applicability and remaining decisions

Synthetic assets and restored identities provide test evidence, not real processor certification.

**Open before D4:** Actual restore and annotation acquisition under qualified profile pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Use frozen source bytes/geometry and independent asset revision registry. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [153-multimodal-model-and-authority.md](../../docs/implementation/153-multimodal-model-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [multimodal_qualification.contract.md](multimodal_qualification.contract.md) · [428-r097-complete-acceptance-inventory.md](../../docs/implementation/428-r097-complete-acceptance-inventory.md) · [429-r098-end-to-end-implementation-schedules.md](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md) · [media_extraction.contract.md](media_extraction.contract.md) · [media_search.contract.md](media_search.contract.md).

**REQ-26EB2109FD51B25FD8F1-R193-01.** A byte-identical asset in another scope MUST NOT silently cross authorization or count as a readable duplicate.

**TEST-26EB2109FD51B25FD8F1-R193-01 (NotRun; verifies REQ-26EB2109FD51B25FD8F1-R193-01).** Tenant A and B each declare equal bytes for image with immutable digest. Admit A only: no B metadata or payload; extraction bound to v1 cannot publish as v2. Restore fixture must invoke zero processor calls. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified multimodal asset owner, policy and recovery/restore..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

MODEL-MEDIA1-range-pure exact immutable revision-bounded byte selector, no extraction/storage/authorization. New independently proposed verification-only attachment: existing source tests/integration/multimodal_assets.rs as one private child module of crates/samueldb-model/src/media/selector.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector model-media1-range-pure (default-off, no combined selectors). Path relative to declaring source directory ../../../../tests/integration/multimodal_assets.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [selector.contract.md](../../crates/samueldb-model/src/media/selector.contract.md).

**REQ-26EB2109FD51B25FD8F1-R196-01.** A verified supplied revision and half-open bounds MUST produce an exact range descriptor only, substituted revision never passes.

**TEST-26EB2109FD51B25FD8F1-R196-01 (NotRun; verifies REQ-26EB2109FD51B25FD8F1-R196-01).** NotRun: R1 length5, [1,4) gives length3, [5,5) empty; [4,6) wrong extent and same [1,4) against R2 both reject. Independent subtraction and immutable ID equality; no byte reads, custody or actual payload. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** broader asset publication, payload read and processor qualification held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/multimodal_assets.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-MULTIMODAL_ASSETS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-26EB2109FD51B25FD8F1-R197-01.** Preserve exact approved role tests/integration/multimodal_assets.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-26EB2109FD51B25FD8F1-R197-01 (NotRun; verifies REQ-26EB2109FD51B25FD8F1-R197-01).** RV197-APPROVAL: compare exact tests/integration/multimodal_assets.contract.md membership and scope VERIFY-MULTIMODAL_ASSETS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — approved fixture-only graph correction

Exercise actual selected Model owner fixture in model-media1-range-pure + model-fixture-verification, through original Resource-funded host and Core/Registry reviewed context. Previous independent host vectors are retained as literal expectations; no new independent runtime qualification or duplicate evidence count.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
