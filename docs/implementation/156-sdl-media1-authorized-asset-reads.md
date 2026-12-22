---
document_id: "SDB-DOC-B4A85BA0A88E8A9A7C90"
title: "SDL-MEDIA1 native media reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/156-sdl-media1-authorized-asset-reads"
contract_level: 3
design_path: "docs/implementation/156-sdl-media1-authorized-asset-reads.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B4A85BA0A88E8A9A7C90-R195-01","REQ-B4A85BA0A88E8A9A7C90-R196-01"]
test_ids: ["TEST-B4A85BA0A88E8A9A7C90-R195-01","TEST-B4A85BA0A88E8A9A7C90-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "69dae2e0f170425d5540c5918f94308087e98358cdfc1e52888f425bddb120b8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d48a6262acafd2f737b4931fb3028bee6d54ccfaed355f9c85b967c4e994383f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-B4A85BA0A88E8A9A7C90-R195-01","test":"TEST-B4A85BA0A88E8A9A7C90-R195-01","status":"NotRun"},{"requirement":"REQ-B4A85BA0A88E8A9A7C90-R196-01","test":"TEST-B4A85BA0A88E8A9A7C90-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-MEDIA1-byte-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-MEDIA1 native media reads

**Revision 034 candidate, design only.** SDL-MEDIA1 binds an exact asset and revision at one authorized immutable snapshot. It adds no disk format, external service, decoder, media playback, writing, or streaming server. It is opted in separately over the [multimodal model](153-multimodal-model-and-authority.md) and a qualified storage/annotation profile.

```text
read = READ MEDIA param AT REVISION param RETURN selection [";"] EOF
selection = METADATA | BYTES RANGE "[" param "," param ")" | ANNOTATIONS KIND ident
```

Use SDL-0 lexical rules, EOF validation, opaque typed named parameters and explicit edition negotiation. The first two parameters must be typed AssetID and RevisionID. Byte indexes are exact nonnegative typed integer inputs compared before machine-size conversion. Kind is a bound registered annotation kind, not a plug-in command or arbitrary decoder selection. No latest/default revision, pathname, URI, SQL fallback, automatic extraction or implicit network activity. Additional reserved words apply to this profile only.

| Selector | Precondition and result |
|---|---|
| METADATA | Grant to inspect exact asset/revision and admitted metadata fields. Return typed information with declared optionality and redacted/denied handling; no raw private stage path, content credential, hidden source IDs or unlicensed annotations. |
| BYTES RANGE [m,n) | Grant to read original bytes, pinned exact revision and verified interval. Return complete authorized Bytes result from [original representation](154-multimodal-ingestion-and-range-integrity.md), never a render/thumbnail. Oversize output or unavailable proof explicitly refuses. |
| ANNOTATIONS KIND name | Grant to inspect the asset and each eligible annotation class/source/selector. Return a complete typed ordered list within budget for this immutable revision, not inferred absence across inaccessible sources. Order exact accepted results by immutable AnnotationID in the authorized scope. |

Current policy applies even if original media and annotations were historically visible. Bind asset and revision together and check kind and signed-off metadata under the same snapshot; distinguish bad revision request, absent authorized output and denial under the existing nondisclosure policy. A progress signal or raw chunk display must not precede final output checks. Overflow, cancellation, artifact loss or a scope change before publication yields no ordinary partial result. Redacted output is explicitly represented by the profile, not coerced into ordinary field Null or an inference result.

Example: `READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$from,$to)`. Known original bytes need no recognized media parser. These reads cannot schedule extraction; approved host workflow, not a parsing side effect, requests it. Verify exact [selectors and lineage](155-multimodal-selectors-and-derived-lineage.md) when attaching annotations and projecting their targets. Broader mixed-mode retrieval remains separately gated.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L18: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L18: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L18: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L18: literal candidate | Review context |
| Behaviour | L6: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L18: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 195 — Candidate design closure

SDL-MEDIA1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

read = READ MEDIA param AT REVISION param RETURN selection [";"] EOF
selection = METADATA | BYTES RANGE "[" param "," param ")" | ANNOTATIONS KIND ident

Retain asset and explicit revision typed parameter roles and disjoint METADATA, BYTES RANGE or ANNOTATIONS KIND selector. Range is half-open typed parameter reference, never byte arithmetic in syntax. No implicit latest, pathname, URI, decoder, fetch or alternate revision.

Exact default-off selector sdl-media1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/media_read.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/media.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [media_read.contract.md](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md) · [media.contract.md](../../crates/languages/samueldb-language-api/src/surface/media.contract.md).

**REQ-B4A85BA0A88E8A9A7C90-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-B4A85BA0A88E8A9A7C90-R195-01 (NotRun; verifies REQ-B4A85BA0A88E8A9A7C90-R195-01).** Governing profile-level acceptance: Positive parse READ MEDIA $asset AT REVISION $rev RETURN ANNOTATIONS KIND note; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example READ MEDIA $asset AT REVISION $rev RETURN BYTES RANGE [$from,$to); negative READ MEDIA $asset RETURN METADATA; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-MEDIA1-byte-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Positive narrowly scoped original-byte range fixture evaluator. Consume one fully supplied immutable synthetic revision object and complete original raw Bytes, known declared length matching actual provided buffer exactly and original asset/revision/coordinate descriptor identity, allowed explicitly supplied range metadata from approved MODEL-MEDIA1-range-pure. No real digest authenticity, verifying archive, bytes provider or content claim; fixture origin known and immutable, not arbitrary source. Authorize fixture mode and exact asset/revision/representation, bounds via model helper before checked host indexing. Compare actual backing length against declared exact length; any mismatch invalid fixture. Return owned exact copied original byte range [start,end), including empty, charged before copy; retain original independently; no decode, transform, partial result, substitute revision, raw stage path, external fetch or annotation metadata. Cancel before complete copy yields no artifact. No provider/actual original byte proof qualification; broader typed METADATA/ANNOTATIONS held.

Select separate default-off query-media1-byte-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/media_read.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [media_read.contract.md](../../crates/samueldb-query/src/execution/media_read.contract.md).

**REQ-B4A85BA0A88E8A9A7C90-R196-01.** The selected QUERY-MEDIA1-byte-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-B4A85BA0A88E8A9A7C90-R196-01 (NotRun; verifies REQ-B4A85BA0A88E8A9A7C90-R196-01).** Complete supplied synthetic bytes [00,11,22,33,44], revision length5, range [1,4) returns [11,22,33], [5,5) empty. Descriptor revision mismatch or declared length6 over same buffer refuses; no inferred digest authority. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-MEDIA1-byte-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
