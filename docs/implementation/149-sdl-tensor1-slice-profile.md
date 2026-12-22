---
document_id: "SDB-DOC-9E3EF6D1CFEFC21CDBE6"
title: "SDL-TENSOR1: exact scientific tensor reads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 195
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/149-sdl-tensor1-slice-profile"
contract_level: 3
design_path: "docs/implementation/149-sdl-tensor1-slice-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9E3EF6D1CFEFC21CDBE6-R195-01"]
test_ids: ["TEST-9E3EF6D1CFEFC21CDBE6-R195-01"]
referenced_requirement_ids: ["F43","F83"]
prior_document_sha256: "503a6180106645bae1d570ebbb6cde8744c841bd9bda819cf3df60609ba3e507"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "72636474df97a2d41b7477ccba767a3845b4be0a537b1ea38c5da2c39824af76"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-9E3EF6D1CFEFC21CDBE6-R195-01","test":"TEST-9E3EF6D1CFEFC21CDBE6-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
---

# SDL-TENSOR1: exact scientific tensor reads

**Revision 033 design candidate · F43/F83.** First native SDL slice and reduction profile for one typed dense tensor at an authorized local snapshot. Requires a separately qualified tensor-capable read view. It does not add tensor storage to the default D1C relational/KV profile, replace the vector profile, run a scientific simulator, or claim conformity with NetCDF, NumPy or any external array format.

```text
tensor_read = FROM TENSOR ident SLICE "[" axis_slice {"," axis_slice} "]"
              (RETURN VALUES | REDUCE (COUNT | SUM | MIN | MAX)) [";"] EOF
axis_slice = unsigned ":" unsigned [":" positive]
```

Numeric tokens are minimal unsigned exact integers, stop exclusive and step default 1. Indices are zero-based in declared descriptor axis order. All axes require a slice, and every slice retains its dimension, even length 0 or 1. No negative indices/steps, omitted ends, ellipsis, flattening, axis-name reorder, rank-0 scalar indexing, boolean/fancy indexing, broadcasting, writable view, multi-tensor join, lazy streaming result or sparse tensor in SDL-TENSOR1. Additional keywords are reserved for this profile only. Parse to exact EOF and refuse before starting data work if capability is unsupported.

Example: `FROM TENSOR samples SLICE [1:4,0:6:2] REDUCE SUM`. The host chooses an authorized snapshot and the named object is bound only within that scope. Binding trusts no client handle that purports to be an engine authority.

## Descriptor and rights

- Registered immutable tensor ID, snapshot, dtype/version, leased shape/axis descriptor and provenance/measurement-context reference. Rank must be positive and lengths nonnegative under checked resource policy. Initial components are homogeneous exact Integer, Decimal or Rational and non-null. Typed null, missing, mixed domains, sparse defaults, NaN, infinities and float coercion are not admitted. A missing dense component is not zero. A zero-length declared dimension is valid and produces zero selected elements when addressed with an empty legal interval.
- Rights must cover selected elements, scientific metadata that will be shown, and aggregate disclosure if requested. First profile needs an authorized rectangular scoped view with complete coverage under a shared policy epoch/version. It cannot substitute an inaccessible cell with zero/Null or leak hidden elements through COUNT or a shape error. Apply rights checks before exposing shape/cardinality detail, including empty slices.
- Axis slots, optional display labels and value units are different namespaces. Slice addresses **axis indices**, not scientific coordinate labels, timestamp lookup, spatial georeferencing or unit conversions. Preserve authorized axis identity/version and measurement provenance in result metadata. COUNT is dimensionless; SUM only for a descriptor that permits exact additive aggregation in its registered unit/context; affine quantities or unsupported units refuse SUM. MIN/MAX need a qualified comparator within the same measurement identity.
- Outputs are bounded complete selected arrays or one exact reducer result, not partial or externally writable views. No inherent need to read the complete source tensor, but a VALUES result can require buffering the complete requested selection. Cancellation before publication releases owned grants without changing stored state.

[Array API indexing](https://data-apis.org/array-api/2025.12/API_specification/indexing.html) is precedent for rank-preserving slices; [NetCDF’s data model](https://docs.unidata.ucar.edu/netcdf-c/current/netcdf_data_model.html) illustrates separate dimensions and scientific metadata. SDL-TENSOR1 uses its own stricter indexing and measurement rules.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L18: literal candidate | Review context |
| Requirements | L17: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L20: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: literal candidate | Review context |
| Security | L13: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L20: literal candidate | Review context |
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

SDL-TENSOR1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun.

Controlling grammar production (existing edition, no new syntax):

tensor_read = FROM TENSOR ident SLICE "[" axis_slice {"," axis_slice} "]"
              (RETURN VALUES | REDUCE (COUNT | SUM | MIN | MAX)) [";"] EOF
axis_slice = unsigned ":" unsigned [":" positive]

Retain ordered literal axis ranges and strides (default one), nonnegative minimal unsigned and positive stride. Preserve explicit zero-width interval and exact rank of syntactic list. Do not bind source shape; no negative or omitted bounds, ellipsis, sparse mode or index reordering. Distinct VALUES and reducer variants.

Exact default-off selector sdl-tensor1-syntax: SDL library lib.rs and only lib.rs, ast/mod.rs, ast/statement.rs, lexer/mod.rs, lexer/scanner.rs, parser/mod.rs, parser/expression.rs, parser/statement.rs, lowering.rs, parser/tensor_slice.rs; language-api library only diagnostics.rs, frontend.rs, lib.rs, request.rs, surface/mod.rs, surface/expression.rs, surface/tensor_slice.rs. SDL normal edges only language-api (same selected neutral variant), resource,error; neutral language-api normal error only. Same prior native library target; no Query/Core/Model/Transaction, external/dev/build edge or additional target. Shared expression/statement roles do not authorize other profiles; model-specific parser selected exactly once.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-language-api/Cargo.toml.contract.md) · [tensor_slice.contract.md](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md) · [tensor_slice.contract.md](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md).

**REQ-9E3EF6D1CFEFC21CDBE6-R195-01.** Selected syntax-only cell MUST parse and lower the exact admitted grammar with preserved tags/spans, no execution authority and exact closed library roles.

**TEST-9E3EF6D1CFEFC21CDBE6-R195-01 (NotRun; verifies REQ-9E3EF6D1CFEFC21CDBE6-R195-01).** Governing profile-level acceptance: Positive parse FROM TENSOR samples SLICE [0:0,0:6:2] RETURN VALUES; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM TENSOR samples SLICE [1:4,0:6:2] REDUCE SUM; negative FROM TENSOR samples SLICE [1:4:0] RETURN VALUES; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Verify complete family contract (positive artifact, negative controls, selected dependency roles and no broader owner effect) independently of individual leaf assertions.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
