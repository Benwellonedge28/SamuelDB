---
document_id: "SDB-DOC-5056E80D55F6147EBD85"
title: "Multimodal reference fixtures, failures and planned files"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/158-multimodal-fixtures-and-paths"
contract_level: 3
design_path: "docs/implementation/158-multimodal-fixtures-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "2cf68c0c8e0461ee80ce08f4bc1a88b36ca0951c003804000b5f246f29a053a0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "04ce0c80d70a40bbd714994e751b4bc3ae0a2c4694e92bc276a43a5deb1467fd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Multimodal reference fixtures, failures and planned files

**Design-only, synthetic fixture.** Original byte sequence is ASCII alpha, one space, beta, then one LF. Logical part boundaries are [0,4), [4,8), [8,11). The independent text selector fixture is decomposed Cafe plus Unicode combining acute in a named exact text representation. Audio fixture is a 96,000-tick approved track with scale 48,000 ticks/second. These values illustrate exact ranges/provenance, not deployed decoders, AI output or verified audio media.

| Fixture | Input | Expected |
|---|---|---|
| M01 | Original length/digest | `11 bytes, SHA-256 87de0dca21b2429312a4b9a9150097c67d3eb2dc2167e862e1055a531b52d248` |
| M02 | Part [0,4) domain digest | `988ccfcaf95c9ef74fa66fa0546528617b6e9fd6f75beb72c3fa747c2bb46a22` |
| M03 | Part [4,8) domain digest | `96636eebfcfc5fb97afcf6d8d1faa8c5018f89b5965c47806d3fd8d49da22a04` |
| M04 | Part [8,11) domain digest | `c3b03600e203d030815c884e7b5dedec5852bc18df32576aa6361f69a92a553a` |
| M05 | Original range [3,9) | `686120626574 (ha bet)` |
| M06 | Original range [4,4) | `authorized empty Bytes, not missing revision` |
| M07 | Decomposed text scalars [4,5) | `U+0301 combining acute, not a UTF-8 byte offset` |
| M08 | Same selector against separately composed replacement | `reject revision/representation mismatch; replacement has four scalars` |
| M09 | Track [48000,96000) at 48000 ticks/s | `[1,2) seconds in this named track; does not identify byte range` |

## Failure and visibility cases

| Case | Test | Required assertion |
|---|---|---|
| MF01 | Copy stops after one staged part or digest/order changes | No published revision; stage remains private. |
| MF02 | Valid BLOB in wrong asset/tenant/revision or missing required part | No partial byte success and no guessed fallback to another rendition. |
| MF03 | Same original digest appears in a second tenant | No shared access/existence disclosure. No inferred dedup authorization. |
| MF04 | User type claim says image but scanner/type provenance unavailable | Opaque storage only if policy allows; no safe-decoded image claim or auto-execution. |
| MF05 | OCR output includes commands/URLs or misleading labels | Stored as typed untrusted content; never treated as instructions or external approval. |
| MF06 | Text revision changes or video orientation/timebase does not match selector | Reject wrong target. No best-effort copy to latest revision. |
| MF07 | Processor returns after replacement/revocation | Attach only to exact eligible source revision if reauthorized, otherwise refuse; no silent correction of current revision. |
| MF08 | Original denied while derived text/index hit exists | No snippet, name, annotation count, thumbnail, score or ordinary existence leak without approved derived release. |
| MF09 | Partial byte proof missing, full verification over budget | Explicit failure, not unverified byte prefix. |
| MF10 | Restore contains assets/annotations | Verify exact retained links and current scope. No replay-driven OCR/transcoding or unapproved external callback. |
| MF11 | Hybrid query finds model score in incompatible embedding space | Refuse, do not normalize by vector length alone or claim exact multimodal ranking. |
| MF12 | Revocation/cancel after private result staged, before publish | No ordinary output or tentative success; close owned handles/pins. |

## Planned source and companion paths

| Source path | Owner | Work |
|---|---|---|
| `crates/samueldb-model/src/media/mod.rs` | model | [Sibling contract](../../crates/samueldb-model/src/media/mod.contract.md). Typed media module facade for immutable revisions, selectors and derived links. No parser or embedded inference authority. |
| `crates/samueldb-model/src/media/asset.rs` | model | [Sibling contract](../../crates/samueldb-model/src/media/asset.contract.md). Scope-bound logical identity and approved revision links. Do not infer equality, access or visibility from content digest. |
| `crates/samueldb-model/src/media/revision.rs` | model | [Sibling contract](../../crates/samueldb-model/src/media/revision.contract.md). Immutable original-byte descriptor, length, digest and representation/profile provenance. |
| `crates/samueldb-model/src/media/selector.rs` | model | [Sibling contract](../../crates/samueldb-model/src/media/selector.contract.md). Typed byte, Unicode scalar, frame-region and track-tick selector bounds tied to exact source revision coordinates. |
| `crates/samueldb-model/src/media/derivation.rs` | model | [Sibling contract](../../crates/samueldb-model/src/media/derivation.contract.md). Bind output representation, source revision set, processor/version, config, quality evidence and publication status. |
| `crates/samueldb-ingestion/src/media_stage.rs` | ingestion | [Sibling contract](../../crates/samueldb-ingestion/src/media_stage.contract.md). Stage bounded opaque original bytes and part evidence under a qualified source scope. Submit revision proposal via existing transaction; never execute file contents. |
| `crates/languages/samueldb-language-api/src/surface/media.rs` | language-api | [Sibling contract](../../crates/languages/samueldb-language-api/src/surface/media.contract.md). Carry unbound scoped media metadata/range/annotation request variants and separate typed reference parameters. |
| `crates/languages/samueldb-sdl/src/parser/media_read.rs` | sdl | [Sibling contract](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md). Parse explicit asset plus revision and supported read selector to EOF. No implicit latest, preview decode, writes or fetch. |
| `crates/samueldb-query/src/execution/media_read.rs` | query | [Sibling contract](../../crates/samueldb-query/src/execution/media_read.contract.md). Read exactly authorized revision metadata, verified original ranges or typed annotation results by bound model providers. Revalidate current scope before publication. |
| `tests/integration/multimodal_assets.rs` | testkit | [Sibling contract](../../tests/integration/multimodal_assets.contract.md). Verify synthetic immutable revisions, selector geometry/time, byte evidence and authorization across stage, publish, read and restore. |

Use existing [atomicity tests](../../tests/integration/transaction_atomicity.contract.md), [authorization tests](../../tests/security/authorization.contract.md), [backup restore](../../tests/integration/backup_restore.contract.md) and proposed multimodal integration below. Fixtures validate exact bytes and coordinates separately from engine, consumer, parser/processor, key management and actual media rendering qualification. No new crate and no source code in this package.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L49: literal candidate | Review context |
| Integration | L49: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L49: literal candidate | Review context |
| Errors | L1: Multimodal reference fixtures, failures and planned files | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: Multimodal reference fixtures, failures and planned files | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L34: Planned source and companion paths | Review section |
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
| Failure/recovery | L18–34, Failure and visibility cases; L20: &#124; Case &#124; Test &#124; Required assertion &#124; | Review applicability and completeness |
| Acceptance evidence | L2–17, Multimodal reference fixtures, failures and planned files; L4: **Design-only, synthetic fixture.** Original byte sequence is ASCII alpha, one space, beta, then one LF. Logical part boundaries are [0,4), [4,8), [8,11). The independent text selector fixture is decomposed Cafe plus Unicode combining acute in a named exact text representation. Audio fixture is a 96,000-tick approved track with scale 48,000 ticks/second. These values illustrate exact ranges/provenance, not deployed decoders, AI output or verified audio media. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
