---
document_id: "SDB-DOC-B4A85BA0A88E8A9A7C90"
title: "SDL-MEDIA1 native media reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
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
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "69dae2e0f170425d5540c5918f94308087e98358cdfc1e52888f425bddb120b8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5e0206f3ff0744d978892274e2aa647077cfd1dcef12794c4bc0438306a3a429"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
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
