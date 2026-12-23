---
document_id: "SDB-DOC-2B3DD80B170B0FC3E25A"
title: "Rust contract: crates/samueldb-governance/src/provenance.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/provenance.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/provenance.contract.md"
implementation_path: "crates/samueldb-governance/src/provenance.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2B3DD80B170B0FC3E25A-813FFB0E44","REQ-2B3DD80B170B0FC3E25A-6D2BA34116","REQ-2B3DD80B170B0FC3E25A-R153-01","REQ-2B3DD80B170B0FC3E25A-R153-02","REQ-2B3DD80B170B0FC3E25A-R173-01","REQ-2B3DD80B170B0FC3E25A-R193-01","REQ-2B3DD80B170B0FC3E25A-R195-01","REQ-2B3DD80B170B0FC3E25A-R196-01","REQ-2B3DD80B170B0FC3E25A-R234-01"]
test_ids: ["TEST-2B3DD80B170B0FC3E25A-A2E94225D0","TEST-2B3DD80B170B0FC3E25A-CC6A21A591","TEST-2B3DD80B170B0FC3E25A-B42D054B72","TEST-2B3DD80B170B0FC3E25A-R153-01","TEST-2B3DD80B170B0FC3E25A-R153-02","TEST-2B3DD80B170B0FC3E25A-R173-01","TEST-2B3DD80B170B0FC3E25A-R193-01","TEST-2B3DD80B170B0FC3E25A-R195-01","TEST-2B3DD80B170B0FC3E25A-R196-01","TEST-2B3DD80B170B0FC3E25A-R234-01"]
referenced_requirement_ids: ["F28","F51","F70","F71","P099"]
prior_document_sha256: "74cfaa4571babef772107cf637647a1cb01d068ce9de8fc6c9b7407b3571755d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c4f6b876317e178e7d42326b3b2e9eb54bd18e39014fa90cdec9f9f3f569de3f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2B3DD80B170B0FC3E25A-813FFB0E44","REQ-2B3DD80B170B0FC3E25A-6D2BA34116"],"dependency":["TEST-2B3DD80B170B0FC3E25A-B42D054B72"],"verification":["TEST-2B3DD80B170B0FC3E25A-B42D054B72"]}}
paired_requirement_tests: [{"requirement":"REQ-2B3DD80B170B0FC3E25A-R153-01","test":"TEST-2B3DD80B170B0FC3E25A-R153-01","status":"NotRun"},{"requirement":"REQ-2B3DD80B170B0FC3E25A-R153-02","test":"TEST-2B3DD80B170B0FC3E25A-R153-02","status":"NotRun"},{"requirement":"REQ-2B3DD80B170B0FC3E25A-R173-01","test":"TEST-2B3DD80B170B0FC3E25A-R173-01","status":"NotRun"},{"requirement":"REQ-2B3DD80B170B0FC3E25A-R193-01","test":"TEST-2B3DD80B170B0FC3E25A-R193-01","status":"NotRun"},{"requirement":"REQ-2B3DD80B170B0FC3E25A-R195-01","test":"TEST-2B3DD80B170B0FC3E25A-R195-01","status":"NotRun"},{"requirement":"REQ-2B3DD80B170B0FC3E25A-R196-01","test":"TEST-2B3DD80B170B0FC3E25A-R196-01","status":"NotRun"},{"requirement":"REQ-2B3DD80B170B0FC3E25A-R234-01","test":"TEST-2B3DD80B170B0FC3E25A-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact provenance proof representation and source authentication interface."}
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["GOV0-EVIDENCE: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-governance/src/provenance.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/provenance.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F28](../../../docs/implementation/features/F28.md), [F51](../../../docs/implementation/features/F51.md), [F70](../../../docs/implementation/features/F70.md), [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized decision and source/reference evidence → scoped immutable metadata fact

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind tenant, epoch, purpose and receipt; publish through owning transaction and redact out-of-scope inputs

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Denied or UnavailableEvidence; never invent provenance

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Authorized receipt sees its origin only; wrong tenant cannot see digest or counts
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Redacted signed evidence without private linkage (R077)

Version the allowlisted projection and record redaction policy provenance. Reissue under newly approved redaction as a separate projection with fresh audience-scoped identity. Do not imply earlier disclosed bytes can be recalled, or offer stable hidden evidence equivalence across audiences.

## Attribute provenance and reclassification (R079)

Link reclassified revision to prior evidence and exact private evaluator/dependency versions. Old report remains evidence of its original epoch, not a current classification or use grant.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M21-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m21-002).

Treat ownership metadata as a scoped historical assertion with issuer, subject lineage and effective revision, not permission. An update of ownership label cannot transfer tenant rights or produce asset bytes. Refuse references from an unrelated lineage even when external IDs or filenames match.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AttachProvenance(verified origin, transformation description, authorized owner result) → scoped immutable provenance fact or refusal.** Distinguish source assertion from independently corroborated authority. Attached source metadata is not execution proof; missing observed decision cannot create a new terminal effect claim, while unchanged signed source declaration can be retained as such.

## Paired interface R091 · K09

[Integration rule K09](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k09) · [Counterpart](../../../crates/samueldb-governance/src/lineage.contract.md).

**K09 producer → Governance Lineage (crates/samueldb-governance/src/lineage.rs).** Produce OriginFact with immutable source identity, exact transformation generation and separate asserted versus verified status. Old revision metadata cannot be rebased to new artifact. Dispose private input evidence after bounded fact creation.

## Paired interface R093 · U06

[Integration rule U06](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u06) · [Counterpart](../../../crates/samueldb-governance/src/quality.contract.md).

**U06 producer → Governance Quality (crates/samueldb-governance/src/quality.rs).** Return candidate scoped provenance evidence with producer identity, fixture version, observed result digest and named oracle version. Distinguish asserted provenance from independently verified provenance. Mismatched fixture bytes cannot use prior attestation; free bounded capture resources before refusal.

## Implementation acceptance R096-OPS-13

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C13.** Attach separately authenticated source assertion and verified owner decision for identical reference A. Facts keep their distinct provenance roles. Replace the owner decision with synthetic external summary using same reference label: zero terminal provenance facts may be installed. Source assertion can remain only within explicitly authorized unverified form; drop private corroboration buffer.

## End-to-end schedule R099-O03-1

[Implementation schedule O03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o03) · [Step 2](../../../crates/samueldb-governance/src/lineage.contract.md#end-to-end-schedule-r099-o03-2) · [Step 3](../../../crates/samueldb-governance/src/evidence_scope.contract.md#end-to-end-schedule-r099-o03-3). Documentary acceptance only; not executed.

**O03 · Capture source evidence.** Record authorized immutable origin and verified transformation witness, keeping unsupported external assertions separate. Controlled case authenticates one source and leaves a second unverified. The unverified source gets no corroborated label even if both share display identifier, and capture scratch is released.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Provenance authority sign-off.** Record authenticated owner decision and immutable source/transform fact independently. Feed same-display unverified source assertion; require it never receives verified lineage or terminal effect attribution. Compare projection under authorized audience to exact evidence type, close provenance buffers and do not modify original owner decision.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Resolve exact origin identity and independently checked owner decision before recording fully verified provenance. Keep externally asserted evidence as such; project only permitted immutable facts through governance scope. Missing corroboration blocks a verified effect attribution, not just an annotation, and no replay or new authority is implied by producing a reference.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** A declared origin without verified source/transform and owner evidence remains an assertion if disclosure permits, never a terminal effect fact. Mismatched artifact revision refuses attribution and frees inspection buffers. Retry requires independently corroborated exact origin and current scope; do not rerun committed work to reconstruct evidence or substitute a same-name artifact.

## Master clause reconciliation R117 M21-004

[Pinned master clause M21-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1083-L1083) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m21-004). Reviewed-partial; design only, runtime NotRun.

Provenance records shall name an exact immutable evidence subject and retain the attestation class separately from transformation recipe and origin reference. Verified signature over an untrusted assertion only verifies signer and bytes, not the attributed effect. After an authorized correction append a new attestation relationship; never rewrite original evidence or promote the old assertion silently.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Origin/provenance claims require separate qualified issuer/transform and owning decision evidence for the claimed source, not merely G1-V exact serialization. Verify verified-fact vs declared-assertion distinction at actual disclosure. When incomplete keep attribution inert/unverified or withhold, never certify ownership/history; requalify precise scope after artifact or authority changes.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Receive checked transformation and decision evidence through core/types/security scopes, not direct WAL/transaction/model imports to infer provenance from internals. Source declarations remain distinct from verified owner effect. Without corroboration refuse positive attribution or retain separately qualified assertion; do not rerun original effect to recreate proof.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Origin attribution worksheet.** Use independently verified source/transform evidence and terminal owner record for exact fixture object. Replace owner record with same-label external assertion; keep permitted assertion clearly distinct and produce no verified effect provenance. Retain immutable digest/generation comparison and scoped reported evidence, with no private input body or executed replay.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-017 · ProvenanceAttestation](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-017)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R116 | Review section |
| Serialization | L99: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R125 | Review section |
| Observability | L27: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2B3DD80B170B0FC3E25A-813FFB0E44 | 12 | requirement_group |
| REQ-2B3DD80B170B0FC3E25A-6D2BA34116 | 17 | requirement_group |
| TEST-2B3DD80B170B0FC3E25A-A2E94225D0 | 22 | evidence_group |
| TEST-2B3DD80B170B0FC3E25A-CC6A21A591 | 71 | evidence_group |
| TEST-2B3DD80B170B0FC3E25A-B42D054B72 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: **AttachProvenance(verified origin, transformation description, authorized owner result) → scoped immutable provenance fact or refusal.** Distinguish source assertion from independently corroborated authority. Attached source metadata is not execution proof; missing observed decision cannot create a new terminal effect claim, while unchanged signed source declaration can be retained as such. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind tenant, epoch, purpose and receipt; publish through owning transaction and redact out-of-scope inputs; existing IDs REQ-2B3DD80B170B0FC3E25A-813FFB0E44, REQ-2B3DD80B170B0FC3E25A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R129; L106: **Dependency/authority guard:** Receive checked transformation and decision evidence through core/types/security scopes, not direct WAL/transaction/model imports to infer provenance from internals. Source declarations remain distinct from verified owner effect. Without corroboration refuse positive attribution or retain separately qualified assertion; do not rerun original effect to recreate proof.; existing IDs TEST-2B3DD80B170B0FC3E25A-B42D054B72 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R116; L88: **Failure decisions:** A declared origin without verified source/transform and owner evidence remains an assertion if disclosure permits, never a terminal effect fact. Mismatched artifact revision refuses attribution and frees inspection buffers. Retry requires independently corroborated exact origin and current scope; do not rerun committed work to reconstruct evidence or substitute a same-name artifact. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R134; L112: **Origin attribution worksheet.** Use independently verified source/transform evidence and terminal owner record for exact fixture object. Replace owner record with same-label external assertion; keep permitted assertion clearly distinct and produce no verified effect provenance. Retain immutable digest/generation comparison and scoped reported evidence, with no private input body or executed replay.; existing IDs TEST-2B3DD80B170B0FC3E25A-B42D054B72 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2B3DD80B170B0FC3E25A-813FFB0E44, REQ-2B3DD80B170B0FC3E25A-6D2BA34116 and existing verification identifiers TEST-2B3DD80B170B0FC3E25A-B42D054B72 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

AttachProvenance consumes verified origin, transformation description and authorized observed result; yields scoped immutable fact or refusal.

Controlling and related design paths: [lineage.contract.md](lineage.contract.md) · [quality.contract.md](quality.contract.md).

### Normative behaviour and paired acceptance

**REQ-2B3DD80B170B0FC3E25A-R153-01.** A signed source declaration MUST remain distinguishable from independently corroborated observed result.

**TEST-2B3DD80B170B0FC3E25A-R153-01 (NotRun; verifies REQ-2B3DD80B170B0FC3E25A-R153-01).** NotRun: Attach signed source assertion without observed effect evidence; assert assertion-only status, no terminal execution proof.

**REQ-2B3DD80B170B0FC3E25A-R153-02.** Transformation and artifact generation MUST remain exact; old metadata cannot be rebased to new bytes.

**TEST-2B3DD80B170B0FC3E25A-R153-02 (NotRun; verifies REQ-2B3DD80B170B0FC3E25A-R153-02).** NotRun: Keep source identity but change transformation digest after review; assert prior corroboration does not certify new derivative.

### Applicability and remaining decisions

Provenance does not own producer execution or qualification oracle.

**Open before D4:** Exact evidence representation and verification of source authenticity remain open.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [lineage.contract.md](lineage.contract.md).

**REQ-2B3DD80B170B0FC3E25A-R173-01.** MUST preserve archive-declared origin separately from externally qualified origin and current freshness. Member closure, local filename or receipt-shaped bytes cannot establish provenance, authorization or execution of effects in another scope.

**TEST-2B3DD80B170B0FC3E25A-R173-01 (NotRun; verifies REQ-2B3DD80B170B0FC3E25A-R173-01).** NotRun: Two AP1 containers are structurally identical but their external source expectations disagree. Retain same structural verdict and leave origin and outcome qualification unresolved rather than merging claims.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Retain provenance assertions with their evidence origin and verification disposition; a self-declared origin cannot upgrade itself after structural verification. Separate exact artifact digest from identity of source transformation and qualified execution observation.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [lineage.contract.md](lineage.contract.md) · [quality.contract.md](quality.contract.md).

**REQ-2B3DD80B170B0FC3E25A-R193-01.** Content identity is not proof of qualified origin or execution.

**TEST-2B3DD80B170B0FC3E25A-R193-01 (NotRun; verifies REQ-2B3DD80B170B0FC3E25A-R193-01).** Two equal artifacts have different claimed origins; only one has externally qualified provenance for its actual transformation. Structural verification leaves second origin unverified.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact provenance proof representation and source authentication interface..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### GOV0-EVIDENCE selected local contract

Own one exact evidence-chain comparison. Request expected basis, artifact digest [u8;32], transform:u64, origin:u64; supplied admitted external witness or Unknown contains identical tuple plus observed verification bool. Return Verified only if full tuple matches and true; mismatching verified tuple ⇒ Mismatch, missing or false verification ⇒ Unverified. Self-declared origin/digest separate and never substitutes independent witness. No digest algorithm or signature verification implemented.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](classification.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [lineage.contract.md](lineage.contract.md) · [quality.contract.md](quality.contract.md) · [residency.contract.md](residency.contract.md) · [retention.contract.md](retention.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-2B3DD80B170B0FC3E25A-R195-01.** Artifact equality alone MUST NOT prove transformation/origin provenance.

**TEST-2B3DD80B170B0FC3E25A-R195-01 (NotRun; verifies REQ-2B3DD80B170B0FC3E25A-R195-01).** Equal digest and transform, different origin ⇒ Mismatch; full matching external witness verified ⇒ Verified; self-declared only ⇒ Unverified.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-governance/src/provenance.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): GOV0-EVIDENCE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2B3DD80B170B0FC3E25A-R196-01.** Preserve exact approved role crates/samueldb-governance/src/provenance.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2B3DD80B170B0FC3E25A-R196-01 (NotRun; verifies REQ-2B3DD80B170B0FC3E25A-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-governance/src/provenance.contract.md membership and scope GOV0-EVIDENCE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exact independently observed tuple comparison

**REQ-2B3DD80B170B0FC3E25A-R234-01.** Match expected basis before inspection; verified witness with full matching identity tuple yields Verified, verified mismatch Mismatch, missing/unverified Unverified. No real signature, digest algorithm or self-provenance.

**TEST-2B3DD80B170B0FC3E25A-R234-01 (NotRun; verifies REQ-2B3DD80B170B0FC3E25A-R234-01).** Equal digest but changed origin mismatch; no witness unverified.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
