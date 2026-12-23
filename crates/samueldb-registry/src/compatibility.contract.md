---
document_id: "SDB-DOC-4675B6808C7890B8A888"
title: "Rust contract: crates/samueldb-registry/src/compatibility.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-registry/src/compatibility.rs"
contract_level: 4
design_path: "crates/samueldb-registry/src/compatibility.contract.md"
implementation_path: "crates/samueldb-registry/src/compatibility.rs"
parent_contract: "docs/implementation/crates/registry.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4675B6808C7890B8A888-813FFB0E44","REQ-4675B6808C7890B8A888-6D2BA34116","REQ-4675B6808C7890B8A888-R149-01","REQ-4675B6808C7890B8A888-R149-02","REQ-4675B6808C7890B8A888-R216-01","REQ-4675B6808C7890B8A888-R223-01"]
test_ids: ["TEST-4675B6808C7890B8A888-A2E94225D0","TEST-4675B6808C7890B8A888-1559B87472","TEST-4675B6808C7890B8A888-462CB555EF","TEST-4675B6808C7890B8A888-R149-01","TEST-4675B6808C7890B8A888-R149-02","TEST-4675B6808C7890B8A888-R216-01","TEST-4675B6808C7890B8A888-R223-01"]
referenced_requirement_ids: ["F01","F53","P099"]
prior_document_sha256: "4dd178c6f644b09fb7b28617b88263b0a84cb7f82fca16d9fe288305174e6434"
source_revision: "Rev145"
coverage_status: "R216 owner-approved Q0 static qualification; selected owner tests Pass; whole-runtime/host qualification separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f6d3261ca3b2b9bba0831a740de214f08b46660bc60c1d93979bacfa718bcb5e"
paired_requirement_tests: [{"requirement":"REQ-4675B6808C7890B8A888-R149-01","test":"TEST-4675B6808C7890B8A888-R149-01","status":"NotRun"},{"requirement":"REQ-4675B6808C7890B8A888-R149-02","test":"TEST-4675B6808C7890B8A888-R149-02","status":"NotRun"},{"requirement":"REQ-4675B6808C7890B8A888-R216-01","test":"TEST-4675B6808C7890B8A888-R216-01","status":"Pass"},{"requirement":"REQ-4675B6808C7890B8A888-R223-01","test":"TEST-4675B6808C7890B8A888-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-registry/src/compatibility.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-registry/src/compatibility.rs` · **Owner:** [registry authority](../../../docs/implementation/crates/registry.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F53](../../../docs/implementation/features/F53.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested codec/behavior revision and provider compatibility evidence yield admissible, incompatible or unsupported status.

This file operates inside the registry boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate proven compatible semantic behavior from successful parsing and check required capability bits as versioned contract inputs.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown mandatory version or unproven semantic compatibility refuses execution despite syntactic acceptance.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A descriptor can inspect a foreign optional form but cannot claim write parity for an unsupported required feature.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Qualify operation, target and semantic edition separately. A read-only decoder that changes ordered comparator behavior on a boundary value may remain inspect-qualified, but cannot qualify ordered probes or durable writes.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-051](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-051), [M56-023](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-023).

Require immutable proof for each advertised operation direction, artifact and data edition. Opaque carrier forwarding and full semantic application are separate capabilities; safe decoder success alone cannot enable write compatibility or permit reinterpretation of older stored values. Demonstrate an unknown descriptor registering no comparators and remaining allowed only on its explicitly permitted opaque path.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AssessProviderPair(required interface tuple, descriptor evidence, exact semantic obligations) → scoped compatibility result.** Compare relevant types and capabilities before binding provider. A descriptor with matching names but changed comparator version enables neither old plan nor automatic migration. A compatible inert result may guide selection but acquires no live port and must drop temporary proof handles.

## Paired interface R090 · D10

[Integration rule D10](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d10) · [Counterpart](../../../crates/samueldb-registry/src/descriptor.contract.md).

**D10 consumer ← Registry Descriptor (crates/samueldb-registry/src/descriptor.rs).** Compare exact candidate descriptor and requested semantic dependencies before classifying accepted, incompatible or unsupported. Same named version with a changed mandatory comparator fails reuse. A positive answer remains inert and releases transient proof handles; it cannot activate a provider.

## Implementation acceptance R097-OPS-19

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D19.** Fixture provider candidate supports exact read decoding and range comparator revision Q. Matching owner request qualifies those two properties; replacing required Q with differently versioned order refuses compatibility even if old data still decodes. Results are inert, and neither case acquires an execution port or silently rebuilds.

## End-to-end schedule R101-O08-1

[Implementation schedule O08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o08) · [Step 2](../../../crates/samueldb-extension-api/src/lib.contract.md#end-to-end-schedule-r101-o08-2) · [Step 3](../../../crates/samueldb-extension-api/src/capability.contract.md#end-to-end-schedule-r101-o08-3). Documentary acceptance only; not executed.

**O08 · Check descriptor semantics.** Compare exact interface/effect and canonical behavior before delivering inert compatibility evidence. A candidate reading old bytes but changing equality cannot replace same descriptor; dispose temporary proof and never activate a candidate during assessment.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Registry compatibility sign-off.** Use explicit current provider tuple plus independent canonical order/equality expectations, not descriptor name or successful byte decode. Candidate reading legacy bytes but changing comparator fails reuse, leaves active generation intact and never lends a live port, even when inspection output alone appears compatible.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Compare qualified ProviderDescriptor and exact required codec/behavior profiles against current independent compatibility evidence. Send inert compatibility facts to selection and transition planning, not runtime authority. Readability without canonical equality/ordering compatibility blocks typed reuse and cannot qualify a writer or replacement by implicit adaptation.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Candidate decoding old values but changing comparator or key identity is incompatible for same-version typed reuse; discard test refs and preserve activated registry. A failed transition does not grant opaque projection automatically. Retry only with separately qualified mapping/migration or explicitly permitted opaque inspection; compatibility proof alone never enables runtime replacement.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/registry.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Compatibility facts shall be keyed by provider kind/identity and qualified semantic family for a specified scope and generation. Changing only implementation identity with same advertised version invalidates prior proof unless exact required obligations independently match. Distinguish ordinary decode from comparator/persistence equivalence; unsupported dimension remains unavailable and may not justify synthesizing a composite supported provider.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Static admitted G1-V volatile provider does not qualify dynamic provider or persistent upgradability. Compatibility must be evidenced per exact descriptor and activation/migration dimension, including comparator/equality and storage/profile effects. Missing dimension leaves reuse/migration disabled; passing read/decode evidence alone permits neither replacement nor automatic fallback to a weaker provider.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Registry takes inert externally supplied descriptor and typed qualification observations via existing resource/error edges, not direct extension, core, storage or codec implementations to determine effects. Unproved compatibility dimension remains unsupported. A readable old descriptor cannot qualify same-version replacement, migration or live port creation.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Provider conformance worksheet.** Compare candidate owner evidence against independent key-order and exact-value oracle across same prior descriptor. A candidate decodes old values but reverses one ordered pair; deny unchanged-version semantic compatibility despite byte readability. Record exact scope/generation and unchanged active binding, with zero activation by compatibility checking itself.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-EXT-008 · Type compatibility edge](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-008)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L59: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-registry/src/compatibility.rs | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4675B6808C7890B8A888-813FFB0E44 | 12 | requirement_group |
| REQ-4675B6808C7890B8A888-6D2BA34116 | 17 | requirement_group |
| TEST-4675B6808C7890B8A888-A2E94225D0 | 22 | evidence_group |
| TEST-4675B6808C7890B8A888-1559B87472 | 61 | evidence_group |
| TEST-4675B6808C7890B8A888-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Required operation/semantic-edition/type/codec tuple plus immutable candidate descriptor and independent conformance evidence → inert compatible, incompatible or unsupported verdict for that exact tuple. Caller may use the verdict in negotiation, but cannot acquire a live port or approve migration from it.

Controlling and related design paths: [registry.md](../../../docs/implementation/crates/registry.md) · [descriptor.contract.md](descriptor.contract.md) · [negotiation.contract.md](negotiation.contract.md) · [registry.contract.md](registry.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [16-extensions-foreign-interfaces.md](../../../docs/implementation/16-extensions-foreign-interfaces.md) · [189-parallel-profile-qualification-matrix.md](../../../docs/implementation/189-parallel-profile-qualification-matrix.md).

### Normative behaviour and paired verification

**REQ-4675B6808C7890B8A888-R149-01.** MUST distinguish syntactic readability from exact meaning, key identity, comparison and operation effects; required semantic dimension without proof remains unsupported. Same-version typed reuse requires actual matching canonical value and comparator behavior, not matching labels or decode success.

**TEST-4675B6808C7890B8A888-R149-01 (NotRun; verifies REQ-4675B6808C7890B8A888-R149-01).** Use an independent ordered-key oracle with integer 9007199254740992 < 9007199254740993. Candidate C reads the prior encoding but its comparison aliases the two values through rounded arithmetic; inspect qualification may remain separate, yet typed ordered reuse and write qualification refuse. Candidate D meets decode and comparison but has no writer proof; no durable/write verdict.

**REQ-4675B6808C7890B8A888-R149-02.** MUST scope compatibility verdict to immutable descriptor digest, exact versions and requested profile/operation; a positive result at one binding cannot authorize replacement under another digest/generation, direction or mode. No unqualified fallback or automatic opaque carriage may be inferred.

**TEST-4675B6808C7890B8A888-R149-02 (NotRun; verifies REQ-4675B6808C7890B8A888-R149-02).** Provide valid read-only compatibility evidence for v1→v2 candidate digest D at generation 4, then request v2→v1 write or digest D2 at generation 5. Both require independent corresponding evidence and refuse if absent; existing active binding and all port counters remain unchanged, temporary proof handles retire.

### Applicability and open decisions

Compatibility handles inert evidence only; numeric/types/encoding owners supply independent semantic proof and profile-specific conversion behavior. No provider replacement, migration, key-order algorithm or persistent data rewrite is owned here.

**Open before D4:** The actual conformance matrix, evidence versions and approved mapping directions remain to be frozen and tested per profile. Static G1-V volatile proof does not qualify D1C or optional interfaces.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.

## Revision 216 — Baseline comparison does not imply specialized eligibility

Samuel approved the Rev215 static Q0 binding direction. This amendment records the selected native owner implementation and narrow evidence; all unqualified broader runtime/hosting/cryptographic claims and older NotRun evidence remain distinct.

**REQ-4675B6808C7890B8A888-R216-01.** Public compare_exact MUST refuse a Q0-specialized offered or expected descriptor; ordinary read/write/key-order semantic facts never constitute Q0 review. Internal specialized field comparison checks exact immutable descriptor and those baseline facts only as one prerequisite of Registry::prepare_q0_static, not as binding, runtime or final transfer proof. Unsupported is explicit, not baseline fallback.

**TEST-4675B6808C7890B8A888-R216-01.** The actual Registry unit q0_review_refuses_ordinary_missing_foreign_and_mismatched_assembly passed: equality plus ordinary facts still produces Unsupported for public compare_exact, reviewed change/missing baseline fact cannot qualify specialized preparation.

Prior document SHA-256 before this amendment: `4041b8fd365e7d9f6a92bd05437186b578891336ee1355f661e4dddcb0cbf0c4`.


## Revision 223 — Scoped D1C-ID1 static Registry qualification

**REQ-4675B6808C7890B8A888-R223-01.** Mode3 full Descriptor equality precedes positive static compatibility; require exact nonzero identity/artifact/provider qualification reference and complete independently reviewed mode3 evidence. Ordinary semantic or Q0 evidence does not satisfy mode3. No physical provider proof is minted.

**TEST-4675B6808C7890B8A888-R223-01 (verifies REQ-4675B6808C7890B8A888-R223-01).** exact_adapter_independent_facts_scope_and_predecessor: each independent evidence omission/provider mismatch/identity mismatch refuses. Independent final evidence is recorded separately; real provider qualification, actual durable recovery, runtime and hosted activation remain NotRun.
