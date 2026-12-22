---
document_id: "SDB-DOC-D5952BB33E13D4A9B5EF"
title: "W1: Bounded typed frames and stream lifecycle"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/186-w1-bounded-typed-frames"
contract_level: 3
design_path: "docs/implementation/186-w1-bounded-typed-frames.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D5952BB33E13D4A9B5EF-R194-01"]
test_ids: ["TEST-D5952BB33E13D4A9B5EF-1E71C31223","TEST-D5952BB33E13D4A9B5EF-R194-01"]
referenced_requirement_ids: ["F17","F24","F25"]
prior_document_sha256: "566496ad21b45f793f0c5ebac09d83805fa7290803109fb31fb3e0757c9ae23b"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99a41ce0acd81dd2c236f571f3da42326184e604efef371636ce12b489a334f9"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-D5952BB33E13D4A9B5EF-1E71C31223"]}}
paired_requirement_tests: [{"requirement":"REQ-D5952BB33E13D4A9B5EF-R194-01","test":"TEST-D5952BB33E13D4A9B5EF-R194-01","status":"NotRun"}]
r194_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit","remaining_gate":"Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun"}
---

# W1: Bounded typed frames and stream lifecycle

**Revision 079:** [Bounded framing](../../crates/samueldb-protocol/src/framing.contract.md) and [whole-bundle negotiation](../../crates/samueldb-protocol/src/negotiation.contract.md) clarify preallocation and prevent mixed offer semantics.

**Revision 047:** [Scoped design refinement](317-r047-query-wire-evolution.md); this takes precedence for its named first profiles only.

**Status:** independent conformance design under F24; F17/F25 consume typed messages. Keep wire prefix, registered tags, exact encodings and extension rules of the existing W1 format. SDL text, AST and grammar are separate; this profile treats query payload as an admitted typed request, not the parser.

## Decoder and budgets
Maintain prefix-incomplete, payload-incomplete and complete-frame states over byte chunks. Validate version/kind, critical flags and checked length against effective frame limit before allocating or charging a declared payload twice. Enforce aggregate per-session and per-stream budgets, advance expected states only after valid fields, reject invalid canonical values/type shapes with registered outcomes. Never treat truncation as clean stream completion or salvage malformed trailing bytes. Separate pre-session grants, frame admission, decoded work and result credit; all sizes and arithmetic are checked under configured host limits. No hardcoded product ceilings or unsafe implementation paths.

Each scoped stream tracks lifecycle, monotonic message position as registered, independent byte/batch credits, cancellation and terminal status. Acquire both credits before sending a result frame, debit actual registered accounting size and one batch only for admitted messages, and reject duplicate/cross-session use. Distinguish stream terminal from committed transaction; cancellation may stop output, not pretend an effect never committed. Terminal/cancel handling releases pending decoder inputs and owned resources exactly once. A lost connection prevents assurance that a terminal message reached the peer. Types preserve exact integer, ratio and decimal scale through all paths; no float coercion or grammar-dependent representation changes.

## Acceptance
- Decode the same fixture at every potential split and with adjacent complete frames in one read; outputs match.
- Incomplete frame on EOF, noncanonical value and invalid critical feature yield explicit refusals without speculative allocation/dispatch.
- Credit grants for only bytes or only batches do not send data; overflowing grants fail closed with bounded accounting.
- Cancel across partial read, queued result, and post-durable decision; verify no duplicate grant release and no false abort.


Generic W1 frames do not implement durable CDC or imply delivery. Charge data-frame credit in exact serialized W1 octets (20-byte prefix plus payload) and one batch for each StreamData envelope in this profile. Negotiated frame payload cap uses the registered payload length, not the credit cost. Control frames consume a separate bounded control grant. Replenishing StreamCredit is not acknowledging database history, and TLS send completion is not an application receipt. Any STREAM2 adapter needs independently qualified checkpoint and delivery evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L10: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L10: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | L12: literal candidate | Review context |
| Behaviour | L10: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L17: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L9: Decoder and budgets | Review section |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L10: literal candidate | Review context |
| Recovery | L12: literal candidate | Review context |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L10: literal candidate | Review context |
| Observability | L21: literal candidate | Review context |
| Testing | L14: Acceptance | Review section |
| Acceptance criteria | L14: Acceptance | Review section |
| Traceability | L21: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D5952BB33E13D4A9B5EF-1E71C31223 | 14 | evidence_group |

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
| Acceptance evidence | L15–24, Acceptance; L16: - Decode the same fixture at every potential split and with adjacent complete frames in one read; outputs match.; existing IDs TEST-D5952BB33E13D4A9B5EF-1E71C31223 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

An independent exact-boundary structural inspection cell W1-INERT0 is proposed for immutable in-process synthetic byte slices only. It reuses 20-byte W1 header structure, zero flags, raw endian fields and the unambiguous Hello/Chosen kind numbers; checks full outer extent and returns a raw borrow without reading embedded values. Full ordered stream fragmentation, canonical CV1 payload parsing, credit transfer, mutation and session operations are outside this cell. The independent qualification contract defines exact work/extent precedence and golden bytes, not a new W1 wire profile or real transport claim.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [187-w1-independent-qualification.md](187-w1-independent-qualification.md) · [framing.contract.md](../../crates/samueldb-protocol/src/framing.contract.md) · [message.contract.md](../../crates/samueldb-protocol/src/message.contract.md).

**REQ-D5952BB33E13D4A9B5EF-R194-01.** The exact-extent structural cell MUST not grant typed payload/fragmentation/credit qualification from successful raw framing inspection.

**TEST-D5952BB33E13D4A9B5EF-R194-01 (NotRun; verifies REQ-D5952BB33E13D4A9B5EF-R194-01).** WI-01–03,06: raw payload abc and empty Chosen-shaped payload may pass structural check only, concatenated frames refused; no claimed CV1, network or StreamData conformance.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no runtime or broader readiness credit.

**Remaining gate:** Owner approval of this narrow design cell; separate actual selected-unit graph, build, grant and synthetic fixture qualification remain NotRun.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
