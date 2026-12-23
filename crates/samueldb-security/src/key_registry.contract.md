---
document_id: "SDB-DOC-8ACFD4FDAEB894FC2B7A"
title: "Contract: crates/samueldb-security/src/key_registry.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/key_registry.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/key_registry.contract.md"
implementation_path: "crates/samueldb-security/src/key_registry.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8ACFD4FDAEB894FC2B7A-R153-01","REQ-8ACFD4FDAEB894FC2B7A-R153-02","REQ-8ACFD4FDAEB894FC2B7A-R163-01","REQ-8ACFD4FDAEB894FC2B7A-R193-01","REQ-8ACFD4FDAEB894FC2B7A-R196-01","REQ-8ACFD4FDAEB894FC2B7A-R197-01","REQ-8ACFD4FDAEB894FC2B7A-R234-01"]
test_ids: ["TEST-8ACFD4FDAEB894FC2B7A-44ED96C780","TEST-8ACFD4FDAEB894FC2B7A-9CEBE5D1FC","TEST-8ACFD4FDAEB894FC2B7A-R153-01","TEST-8ACFD4FDAEB894FC2B7A-R153-02","TEST-8ACFD4FDAEB894FC2B7A-R163-01","TEST-8ACFD4FDAEB894FC2B7A-R193-01","TEST-8ACFD4FDAEB894FC2B7A-R196-01","TEST-8ACFD4FDAEB894FC2B7A-R197-01","TEST-8ACFD4FDAEB894FC2B7A-R234-01"]
referenced_requirement_ids: []
prior_document_sha256: "232c525b2651148a658fb239fbb153d0de1877ae42e0a525e1d8f05d1e8a4ec4"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3b3ab559654a8d42f4fd99dbccfbbc86654fb86170398e0e2da069f525771b21"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-8ACFD4FDAEB894FC2B7A-9CEBE5D1FC"],"verification":["TEST-8ACFD4FDAEB894FC2B7A-9CEBE5D1FC"]}}
paired_requirement_tests: [{"requirement":"REQ-8ACFD4FDAEB894FC2B7A-R153-01","test":"TEST-8ACFD4FDAEB894FC2B7A-R153-01","status":"NotRun"},{"requirement":"REQ-8ACFD4FDAEB894FC2B7A-R153-02","test":"TEST-8ACFD4FDAEB894FC2B7A-R153-02","status":"NotRun"},{"requirement":"REQ-8ACFD4FDAEB894FC2B7A-R163-01","test":"TEST-8ACFD4FDAEB894FC2B7A-R163-01","status":"NotRun"},{"requirement":"REQ-8ACFD4FDAEB894FC2B7A-R193-01","test":"TEST-8ACFD4FDAEB894FC2B7A-R193-01","status":"NotRun"},{"requirement":"REQ-8ACFD4FDAEB894FC2B7A-R196-01","test":"TEST-8ACFD4FDAEB894FC2B7A-R196-01","status":"NotRun"},{"requirement":"REQ-8ACFD4FDAEB894FC2B7A-R197-01","test":"TEST-8ACFD4FDAEB894FC2B7A-R197-01","status":"NotRun"},{"requirement":"REQ-8ACFD4FDAEB894FC2B7A-R234-01","test":"TEST-8ACFD4FDAEB894FC2B7A-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact key registry inventory and dependency/retirement fence protocol."}
r196_review: {"disposition":"KEY0-METADATA scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["KEY0-METADATA: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-security/src/key_registry.rs

**Proposed Safe Rust source, not implemented.** Owner: security. [Profile](../../../docs/implementation/168-p1r1-protected-object-format.md) · [Authority and restore](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Control context-bound wrapping records, immutable identity, key lifecycle and scoped retirement leases.

## Required acceptance
P02/P04/P05/P08/P09; refuse stale or unresolved key authority.

## Restart-safe rewrap runs (R072)

Own immutable rewrap-run identity, exact source root and custody scope, prior/target immutable KeyRefs, nonwrapping active target epoch and ordered exact work-set digest. Keep checked bounded cursor and cumulative grant usage. Resume validates source inventory proof and current target epoch; K3 supersedes a K2 run rather than changing any work item to K3 in place.

## Redacted signed evidence without private linkage (R077)

Bind exported projection signatures to qualified public signer lineage, purpose and audience separate from private-chain verifier rights. Rotation preserves permitted verification of old immutable projection bytes using independently admitted trust; it creates no resolver grant or private link. Honor key compromise and trust-policy refusal independently.

## Derived export custody and destination proof (R078)

Bind export wrapper to exact recipient custody identity, immutable artifact/derivation digest, export ID and allowed artifact kind. Live wrapper/alias prior to derivation cannot be reused. Same display key name in another custody domain is a different authority.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CheckRetirementEvidence(key identity, dependency inventory generation, scoped authority proof) → retirement eligibility or unresolved.** Check held restore pins and incomplete discovery before granting eligibility. An unknown backing-object reference blocks old-key retirement despite a successful new-key rewrap report. Eligibility is not disposal, and this seam creates no protected writer.

## Paired interface R091 · K07

[Integration rule K07](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k07) · [Counterpart](../../../crates/samueldb-security/src/key_management.contract.md).

**K07 producer → Security Key Management (crates/samueldb-security/src/key_management.rs).** Supply ExactKeyBinding with immutable custody ID, key generation, allowed purpose and qualified lifecycle state. Display aliases are informational. If current binding is unresolved do not resolve by an alias that now points to a different generation; drop lookup lease.

## Implementation acceptance R097-OPS-25

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D25.** An approved retirement review finds all qualified known references ended for immutable K1 and produces eligibility only. Introduce one unresolved backup binding under same display alias: eligibility refuses until exact evidence is resolved. Zero custody disposal calls for both review branches and no writable profile activation.

## End-to-end schedule R100-O07-1

[Implementation schedule O07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o07) · [Step 2](../../../crates/samueldb-security/src/key_management.contract.md#end-to-end-schedule-r100-o07-2) · [Step 3](../../../crates/samueldb-security/src/encryption.contract.md#end-to-end-schedule-r100-o07-3). Documentary acceptance only; not executed.

**O07 · Resolve key by immutable reference.** Resolve exact immutable key and custody scope for supported read-only verification, never by mutable display alias fallback. Rotating alias away from referenced key or unresolved old eligibility produces no replacement evidence. Dispose lookup lease without any disposal or activation.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Retirement evidence sign-off.** Match immutable key identity to independent inventory of archive/dependency references and carry exact live hold/pin evidence. A single unresolved retained archive blocks retirement eligibility despite alias rotation and successful rewrap elsewhere. Even approved eligibility registers zero physical disposal or new writer privileges without distinct owner action.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Validate immutable key/custody reference plus lifecycle and exact evidence scope before supplying registry records to KeyCustodian; key material stays outside registry views. Retirement requires known approved dependencies/holds and retained reference proof before use by custody owner. Unresolved archive/key identity cannot be repaired by mutable alias fallback or writer activation.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unresolved referenced key or incomplete archive/hold inventory blocks authorized retirement or custody transfer even if newest alias resolves. Dispose scoped assessment refs without deleting or activating provider. Retry when exact immutable references and independent owner proof are known under current profile; redirecting alias cannot resolve old-key retention.

## Master clause reconciliation R118 M20-014

[Pinned master clause M20-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1068-L1068) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m20-014). Reviewed-partial; design only, runtime NotRun.

Maintain explicit separation between target-generation activation, verified rewrap completeness and old-key retirement eligibility. A successfully published target cannot prove absence of references to the predecessor: require immutable pinned inventory, hold and qualified custody evidence for owner assessment. Missing old-key reference evidence blocks retirement despite perfect new-key samples; don't rewrite previous artifact key references during lookup.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Protected key inventory/rotation/retirement authority is external to G1-V and optional for qualified protected profiles only. Need exact key/copy lineage, current custody, retained hold/recovery proof and blocked-retirement controls. Without complete evidence do not retire keys, activate rotation peers or promote protected writers; do not infer eligibility from successful alias change or rewrap alone.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Registry within security records exact scope/custody/key identities under approved core/platform/resource types, not direct storage/backup/WAL inventory traversal or disposal. Depend on independent owner reference evidence for assessment. Unresolved copy or hold means no loan/retirement eligibility; an alias move or rotation status cannot substitute for exact retained dependencies.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Retained key evidence worksheet.** Protected read-only fixture has one verified admitted retained archive over K1; independently enumerate one still-owned reference while a synthetic successor alias exists. A matching current registry/key lookup may serve exact qualified read; retirement review must remain blocked when ref remains or completeness is unknown. Collect adjudication and zero disposal evidence; do not exercise write or actual key rotation.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-021 · ProtectedKeyReference](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-021)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L77: Dependency and authority boundary R130 | Review section |
| Requirements | L87: literal candidate | Review context |
| Invariants | L45: literal candidate | Review context |
| Dependencies | L53: Build prerequisites and handoff R112 | Review section |
| Data model | L91: literal candidate | Review context |
| Interfaces | L19: Derived export custody and destination proof (R078) | Review section |
| Behaviour | L57: literal candidate | Review context |
| Integration | L23: Implementation handoff R086 | Review section |
| Concurrency | L27: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L51: literal candidate | Review context |
| Security | L1: Contract: crates/samueldb-security/src/key_registry.rs | Review section |
| Errors | L59: Failure decisions R116 | Review section |
| Recovery | L59: Failure decisions R116 | Review section |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L71: Release qualification relevance R124 | Review section |
| Observability | L15: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8ACFD4FDAEB894FC2B7A-44ED96C780 | 47 | evidence_group |
| TEST-8ACFD4FDAEB894FC2B7A-9CEBE5D1FC | 83 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L24–29, Implementation handoff R086; L28: **CheckRetirementEvidence(key identity, dependency inventory generation, scoped authority proof) → retirement eligibility or unresolved.** Check held restore pins and incomplete discovery before granting eligibility. An unknown backing-object reference blocks old-key retirement despite a successful new-key rewrap report. Eligibility is not disposal, and this seam creates no protected writer. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L78–83, Dependency and authority boundary R130; L82: **Dependency/authority guard:** Registry within security records exact scope/custody/key identities under approved core/platform/resource types, not direct storage/backup/WAL inventory traversal or disposal. Depend on independent owner reference evidence for assessment. Unresolved copy or hold means no loan/retirement eligibility; an alias move or rotation status cannot substitute for exact retained dependencies.; existing IDs TEST-8ACFD4FDAEB894FC2B7A-9CEBE5D1FC | Review applicability and completeness |
| Failure/recovery | L60–65, Failure decisions R116; L64: **Failure decisions:** Unresolved referenced key or incomplete archive/hold inventory blocks authorized retirement or custody transfer even if newest alias resolves. Dispose scoped assessment refs without deleting or activating provider. Retry when exact immutable references and independent owner proof are known under current profile; redirecting alias cannot resolve old-key retention. | Review applicability and completeness |
| Acceptance evidence | L84–89, Implementation evidence packet R132; L88: **Retained key evidence worksheet.** Protected read-only fixture has one verified admitted retained archive over K1; independently enumerate one still-owned reference while a synthetic successor alias exists. A matching current registry/key lookup may serve exact qualified read; retirement review must remain blocked when ref remains or completeness is unknown. Collect adjudication and zero disposal evidence; do not exercise write or actual key rotation.; existing IDs TEST-8ACFD4FDAEB894FC2B7A-9CEBE5D1FC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ExactKeyBinding and CheckRetirementEvidence tie immutable custody identity/key generation to purpose and current inventory; return eligible binding/retirement or unresolved.

Controlling and related design paths: [key_management.contract.md](key_management.contract.md) · [encryption.contract.md](encryption.contract.md).

### Normative behaviour and paired acceptance

**REQ-8ACFD4FDAEB894FC2B7A-R153-01.** Retirement MUST remain blocked while backing-object or restore-pin coverage is incomplete.

**TEST-8ACFD4FDAEB894FC2B7A-R153-01 (NotRun; verifies REQ-8ACFD4FDAEB894FC2B7A-R153-01).** NotRun: Finish rewrap of known objects but leave one unresolved restore inventory item; assert no retirement eligibility.

**REQ-8ACFD4FDAEB894FC2B7A-R153-02.** Rewrap or alias updates MUST NOT change immutable identity of old protected records.

**TEST-8ACFD4FDAEB894FC2B7A-R153-02 (NotRun; verifies REQ-8ACFD4FDAEB894FC2B7A-R153-02).** NotRun: Rewrap known object under successor generation while old object is pinned; verify old descriptor still resolves original binding, not successor alias.

### Applicability and remaining decisions

Retirement eligibility is not physical disposal or permission to activate a writer.

**Open before D4:** Exact key inventory coverage, rewrap restart evidence and lifecycle implementation remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Existing P1R1 profile only. This clarifies operational custody, not algorithms, protected-format codes, dependencies, authority selection, strong-ID interoperability or activation.

Controlling design references: [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-8ACFD4FDAEB894FC2B7A-R163-01.** Registry MUST arbitrate lease admission and retirement against the same expected authoritative generation with exact live/snapshot/archive/restore/hold dependency evidence. Missing coverage or stale version MUST retain the prior active closure state without destructive authority.

**TEST-8ACFD4FDAEB894FC2B7A-R163-01 (NotRun; verifies REQ-8ACFD4FDAEB894FC2B7A-R163-01).** NotRun: Check closure at generation 7 while a synthetic restore lease wins and advances the closure-visible state; the stale retirement loses. In the opposite order, the attempted late lease fails without custody access.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Track immutable version identity separately from alias and lifecycle state. Eligibility for retirement requires consistent dependency evidence and matching authoritative generation; unresolved pending leases block retirement without fabricating closure. Administrative alias updates do not change dependency bindings for existing protected records.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [key_management.contract.md](key_management.contract.md) · [retention.contract.md](../../samueldb-governance/src/retention.contract.md).

**REQ-8ACFD4FDAEB894FC2B7A-R193-01.** Previously admitted old-generation dependency cannot be re-bound by alias rename.

**TEST-8ACFD4FDAEB894FC2B7A-R193-01 (NotRun; verifies REQ-8ACFD4FDAEB894FC2B7A-R193-01).** Alias moves A→B; archive still depends on A and restore lease observation unresolved. A retirement refuses and B remains independent; no destructive operation inferred from current alias.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact key registry inventory and dependency/retirement fence protocol..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own KEY0 immutable key registry transition proposals. Atomic two-record activation proposal matches tenant/domain/expected gen/epoch, exact distinct ActiveWrite predecessor and Pending successor and current independent qualification/approval; checked successor gen/epoch, both states change together, no actual commit. Retirement proposal from exact ReadOnly only with all seven proof classes CompleteZero (unknown or present blocks), checked authority generation; no destruction/unwrap/provider access. No actual writer/lease authority.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [key_management.contract.md](key_management.contract.md) · [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-8ACFD4FDAEB894FC2B7A-R196-01.** KEY0 key registry MUST produce only coupled generation/epoch rotation proposal or exact closed-dependency retirement proposal without destructive or actual activation effect.

**TEST-8ACFD4FDAEB894FC2B7A-R196-01 (NotRun; verifies REQ-8ACFD4FDAEB894FC2B7A-R196-01).** KEY0-R: gen7 epoch4 predecessor ActiveWrite A/successor Pending B qualified+approved ⇒ proposed A ReadOnly,B ActiveWrite gen8 epoch5; same key/foreign domain stale; ReadOnly retirement with Unknown archive refuses, complete zero all seven yields Retired plan only; overflow refuses.

**Design handoff disposition:** KEY0-METADATA scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/key_registry.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): KEY0-METADATA. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8ACFD4FDAEB894FC2B7A-R197-01.** Preserve exact approved role crates/samueldb-security/src/key_registry.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8ACFD4FDAEB894FC2B7A-R197-01 (NotRun; verifies REQ-8ACFD4FDAEB894FC2B7A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/key_registry.contract.md membership and scope KEY0-METADATA with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exact coupled rotation and seven-class closure proposals

**REQ-8ACFD4FDAEB894FC2B7A-R234-01.** Metadata KeyRef only, nonzero exact identity and version, same store/scope/domain distinct selected predecessor/successor with exact current generation/epoch, qualification and approval matching both observations. Coupled checked successor plan changes states together, no actual activation. Retirement exact ReadOnly unquarantined key and seven class closure: Present blocks, Unknown unresolved, all zero checked generation successor only. No actual key, crypto, physical destroy.

**TEST-8ACFD4FDAEB894FC2B7A-R234-01 (NotRun; verifies REQ-8ACFD4FDAEB894FC2B7A-R234-01).** Coupled A ReadOnly/B ActiveWrite gen8/epoch5, same immutable identity refusal, each of seven unknown/present classes refuses retirement; full closure proposal only.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
