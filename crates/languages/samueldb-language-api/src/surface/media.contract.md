---
document_id: "SDB-DOC-6F0289FCFFD4390C9445"
title: "Contract: crates/languages/samueldb-language-api/src/surface/media.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/media.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/media.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/media.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6F0289FCFFD4390C9445-R153-01","REQ-6F0289FCFFD4390C9445-R153-02","REQ-6F0289FCFFD4390C9445-R193-01","REQ-6F0289FCFFD4390C9445-R195-01","REQ-6F0289FCFFD4390C9445-R196-01","REQ-6F0289FCFFD4390C9445-R236-01"]
test_ids: ["TEST-6F0289FCFFD4390C9445-6FF1BE9AF5","TEST-6F0289FCFFD4390C9445-108F977BCC","TEST-6F0289FCFFD4390C9445-R153-01","TEST-6F0289FCFFD4390C9445-R153-02","TEST-6F0289FCFFD4390C9445-R193-01","TEST-6F0289FCFFD4390C9445-R195-01","TEST-6F0289FCFFD4390C9445-R196-01","TEST-6F0289FCFFD4390C9445-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "0be534751518249c6a99420f9537b1b52cb67eb226f05481126b7aabf6853cb2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2e56ac301902cd11b7614fb78ac367705a9634c2276912788c97092d2f523ca2"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-6F0289FCFFD4390C9445-108F977BCC"],"verification":["TEST-6F0289FCFFD4390C9445-108F977BCC"]}}
paired_requirement_tests: [{"requirement":"REQ-6F0289FCFFD4390C9445-R153-01","test":"TEST-6F0289FCFFD4390C9445-R153-01","status":"NotRun"},{"requirement":"REQ-6F0289FCFFD4390C9445-R153-02","test":"TEST-6F0289FCFFD4390C9445-R153-02","status":"NotRun"},{"requirement":"REQ-6F0289FCFFD4390C9445-R193-01","test":"TEST-6F0289FCFFD4390C9445-R193-01","status":"NotRun"},{"requirement":"REQ-6F0289FCFFD4390C9445-R195-01","test":"TEST-6F0289FCFFD4390C9445-R195-01","status":"NotRun"},{"requirement":"REQ-6F0289FCFFD4390C9445-R196-01","test":"TEST-6F0289FCFFD4390C9445-R196-01","status":"NotRun"},{"requirement":"REQ-6F0289FCFFD4390C9445-R236-01","test":"TEST-6F0289FCFFD4390C9445-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Media revision descriptor and verified provider range"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-MEDIA1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/media.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [Multimodal model](../../../../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry unbound scoped media metadata/range/annotation request variants and separate typed reference parameters.

## Required acceptance
No raw path, decoder, model process or authorization handle accepted from syntax.

## Typed frontend request boundaries (R081)

Represent metadata, byte-range and annotation requests as disjoint shapes with separate typed reference slots; never coerce a text parameter into a locator. Validate range shape without accessing the asset or reporting its size. Supplying an annotation selector in a byte request yields pre-dispatch refusal rather than a fallback full-content read.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input VersionedMediaReadSyntax and selector reference; output inert source revision/selector/projection roles, not verified ranges. Require exact declared role class and preserve source binding through lowering; grant and byte-bound checks remain downstream. Fixture: a metadata projection does not become an original-byte request when selector is omitted; unsupported fallback source refuses.

## Paired interface R092 · Q03

[Integration rule Q03](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q03) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md).

Q03 consumer of SDL parser/media_read. Match declared immutable revision and selector role to selected syntax profile; forward inert contract to binder for proof of actual extent, representation and read grant. Fixture: valid byte-range syntax is not exposure permission; unregistered alias for representation cannot imply original contents or disclose dimensions.

## Paired interface R093 · Q19

[Integration rule Q19](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q19) · [Counterpart](../../../../../crates/samueldb-query/src/execution/media_read.contract.md).

Q19 controlling inert source for media-read binding. Preserve asset revision selector and declared role, including distinct metadata, byte and annotation reads; representation choice is not inferred. Fixture: metadata-only syntax doesn't grant original bytes; a typed selector requests matching coordinate context, not cross-revision relocation.

## Implementation acceptance R097-LANGUAGE-06

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

From one pinned SDL-MEDIA1 source, preserve AssetID and RevisionID roles and METADATA selector in the inert handoff. Inject an omitted selector alongside the same IDs: assert invalid surface shape with zero byte, annotation or metadata reads and no inferred request.

## End-to-end schedule R101-L04-2

[Implementation schedule L04](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l04) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#end-to-end-schedule-r101-l04-1) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/request.contract.md#end-to-end-schedule-r101-l04-3). Documentary acceptance only; not executed.

L04 · Step 2 of 3. Accept L04 as an inert original-byte selector, not a metadata or annotation disclosure. Pass AssetID, RevisionID and both endpoint roles without opening bytes or claiming verified range. Fault-inject an unregistered rendition role into an otherwise identical candidate and assert typed selector refusal before constructing the outgoing surface; retain no partial projection and issue no provider call.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Compare with a hand-built selector record original bytes at one named AssetID/RevisionID pair with lower then upper bound. The media-surface owner must attest to the admitted inert record, the injected rendition refusal and zero provider opens. Block sign-off for a claimed verified extent, a metadata/projection fallback or an outgoing selector after the unregistered rendition is offered.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use the qualified SDL-MEDIA1 parser's complete versioned asset/revision and selector roles as the prerequisite. Check representation role and preserve endpoint order, then send the shared binder the exact metadata, original-byte or annotation intent. The binder owns extent and access proof. No qualified revision or unrecognized selector stops the surface before any media open or fallback.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Matching typed AssetID/RevisionID and a supported original-byte selector produce an inert request; actual byte release also requires exact verified extent and current rights. An unregistered rendition or mismatched revision cannot yield metadata or a partial range. Drop private selector/read buffers and preserve nondisclosure; retry against a newly qualified exact revision/selector, never via implicit latest or another representation.

## Master clause reconciliation R119 M08-010

[Pinned master clause M08-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L297-L297) · [Reconciliation register](../../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m08-010). Reviewed-partial; design only, runtime NotRun.

For the binary data obligation preserve the original-byte selector at its exact immutable revision and keep it distinct from metadata or annotation output. The qualified SDL-MEDIA1 surface transfers inert roles only; authorization, range integrity and complete original-byte evidence remain with binding and the media provider.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-MEDIA1 is an opt-in exact-revision read profile, not a property of G1-V or generic Binary support. Require independent asset/revision/selector evidence and qualified representation integrity and disclosure at binding. Missing original-byte rights or range proof stops that release path; keep unqualified selectors disabled instead of returning current, a rendition or metadata as a fallback.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Preserve exact AssetID/RevisionID parameter roles and the declared selector as language-api roles, not verified original bytes. Do not import media, storage or annotation implementation to chase revisions or check extents. Binding and the qualified media owner independently prove scope, selector and representation; unknown proof means no raw content, metadata fallback or inferred latest source.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Submit exact authorized AssetID and RevisionID and BYTES RANGE [2,4) via the typed endpoint slots on a source with verified original bytes 0A 0B 0C 0D 0E; expected original output 0C 0D. Reuse asset and endpoints with unrelated revision proof or metadata-only rights: refuse without byte preview. Retain selector/role proof independently from binding rights, final read counter and publication output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L55: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R127 | Review section |
| Requirements | L49: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/media.rs | Review section |
| Behaviour | L13: literal candidate | Review context |
| Integration | L15: Implementation handoff R088 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L57: Failure decisions R112 | Review section |
| Recovery | L57: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L69: Release qualification relevance R122 | Review section |
| Observability | L45: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6F0289FCFFD4390C9445-6FF1BE9AF5 | 45 | evidence_group |
| TEST-6F0289FCFFD4390C9445-108F977BCC | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R088; L20: Input VersionedMediaReadSyntax and selector reference; output inert source revision/selector/projection roles, not verified ranges. Require exact declared role class and preserve source binding through lowering; grant and byte-bound checks remain downstream. Fixture: a metadata projection does not become an original-byte request when selector is omitted; unsupported fallback source refuses. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R127; L80: Preserve exact AssetID/RevisionID parameter roles and the declared selector as language-api roles, not verified original bytes. Do not import media, storage or annotation implementation to chase revisions or check extents. Binding and the qualified media owner independently prove scope, selector and representation; unknown proof means no raw content, metadata fallback or inferred latest source.; existing IDs TEST-6F0289FCFFD4390C9445-108F977BCC | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R112; L62: Matching typed AssetID/RevisionID and a supported original-byte selector produce an inert request; actual byte release also requires exact verified extent and current rights. An unregistered rendition or mismatched revision cannot yield metadata or a partial range. Drop private selector/read buffers and preserve nondisclosure; retry against a newly qualified exact revision/selector, never via implicit latest or another representation. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R131; L86: Submit exact authorized AssetID and RevisionID and BYTES RANGE [2,4) via the typed endpoint slots on a source with verified original bytes 0A 0B 0C 0D 0E; expected original output 0C 0D. Reuse asset and endpoints with unrelated revision proof or metadata-only rights: refuse without byte preview. Retain selector/role proof independently from binding rights, final read counter and publication output.; existing IDs TEST-6F0289FCFFD4390C9445-108F977BCC | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Unbound revision-bound metadata, range and annotation roles.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [153-multimodal-model-and-authority.md](../../../../../docs/implementation/153-multimodal-model-and-authority.md) · [media_read.contract.md](../../../samueldb-sdl/src/parser/media_read.contract.md).

### Normative behaviour and paired acceptance

**REQ-6F0289FCFFD4390C9445-R153-01.** MUST keep annotation and byte-range selector categories disjoint without broadening a malformed selector into a whole asset read

**TEST-6F0289FCFFD4390C9445-R153-01 (NotRun; verifies REQ-6F0289FCFFD4390C9445-R153-01).** NotRun: place an annotation selector on the byte-range variant and verify invalid construction

**REQ-6F0289FCFFD4390C9445-R153-02.** MUST preserve typed reference slots and refuse coercion of text into locator or authorized asset reference

**TEST-6F0289FCFFD4390C9445-R153-02 (NotRun; verifies REQ-6F0289FCFFD4390C9445-R153-02).** NotRun: provide a text that looks like a filesystem path in an asset slot and assert no asset handle issued

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Keep range, metadata and annotation selectors mutually exclusive and tied to an explicit revision slot. Byte units and scalar/frame selector units cannot share an untyped numeric field. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [153-multimodal-model-and-authority.md](../../../../../docs/implementation/153-multimodal-model-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-6F0289FCFFD4390C9445-R193-01.** Keep range, metadata and annotation selectors mutually exclusive and tied to an explicit revision slot; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-6F0289FCFFD4390C9445-R193-01 (NotRun; verifies REQ-6F0289FCFFD4390C9445-R193-01).** Same asset with two revision slots remains two distinct requests; no implicit latest or byte-to-frame conversion.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Media revision descriptor and verified provider range.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-MEDIA1-syntax: Own only the positively constructible selected inert neutral variant. Retain asset and explicit revision typed parameter roles and disjoint METADATA, BYTES RANGE or ANNOTATIONS KIND selector. Range is half-open typed parameter reference, never byte arithmetic in syntax. No implicit latest, pathname, URI, decoder, fetch or alternate revision. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral media variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [156-sdl-media1-authorized-asset-reads.md](../../../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [media_read.contract.md](../../../samueldb-sdl/src/parser/media_read.contract.md).

**REQ-6F0289FCFFD4390C9445-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-6F0289FCFFD4390C9445-R195-01 (NotRun; verifies REQ-6F0289FCFFD4390C9445-R195-01).** Neutral media carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse READ MEDIA $asset AT REVISION $rev RETURN ANNOTATIONS KIND note; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$from,$to); negative READ MEDIA $asset RETURN METADATA; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/media.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-MEDIA1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6F0289FCFFD4390C9445-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/media.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6F0289FCFFD4390C9445-R196-01 (NotRun; verifies REQ-6F0289FCFFD4390C9445-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/media.contract.md membership and scope SDL-MEDIA1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-6F0289FCFFD4390C9445-R236-01: This role MUST preserve inert borrowed asset/revision selector, preserving exact source spans rather than resolving asset IDs. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-6F0289FCFFD4390C9445-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
