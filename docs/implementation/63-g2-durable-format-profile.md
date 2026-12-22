---
document_id: "SDB-DOC-D03A0C347CDD72CA0262"
title: "G2-D1: byte-exact durable format candidate"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/63-g2-durable-format-profile"
contract_level: 3
design_path: "docs/implementation/63-g2-durable-format-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D03A0C347CDD72CA0262-R159-01","REQ-D03A0C347CDD72CA0262-R160-01"]
test_ids: ["TEST-D03A0C347CDD72CA0262-R159-01","TEST-D03A0C347CDD72CA0262-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "6dc3db47cc5e0d1717b0045b11f3fac08b616bf5d5d38aba276af04d5917e35f"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "02867de5749f9ff8fed787d49e9dfcc2a808cb66dffe4ac68cbc9483ac0fc74a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D03A0C347CDD72CA0262-R159-01","test":"TEST-D03A0C347CDD72CA0262-R159-01","status":"NotRun"},{"requirement":"REQ-D03A0C347CDD72CA0262-R160-01","test":"TEST-D03A0C347CDD72CA0262-R160-01","status":"NotRun"}]
---

# G2-D1: byte-exact durable format candidate

**Revision 013 follow-on:** [D1C mode 2](70-d1c-typed-embedded-profile.md) gives a distinct opt-in profile for typed catalog and rows; it reuses the D1 containers without changing these mode 1 fixtures.
**Revision 012, synthetic local development only.** This defines concrete candidate bytes for the G2 format already narrowed in [Revision 011](55-g2-implementation-baseline.md). It is not a frozen production/public format, proof of crash safety, or a working engine. Use Safe Rust only. G3 protected profiles, public wire promises, remote auth, distributed durability and production data are outside this candidate. CRC32C is accidental-corruption detection, SHA-256 binds exact bytes for structural verification; neither alone supplies adversarial authentication. P1 remains separate and unqualified. Do not place real records in this synthetic profile.
 
## Reading order and precedence
| Layer | Controlling candidate |
|---|---|
| Store identity, active descriptor, safe recovery selection | [Bootstrap and authority slots](64-store-bootstrap-and-authority-slots.md) |
| Frame fields, admitted/rejected/committed bytes, digest preimages | [Transaction payload registry](65-wal-payload-and-chain-encoding.md) |
| Checkpoint tables, segments/chunks and retained outcome checkpoint | [Manifest and checkpoint payloads](66-manifest-and-checkpoint-payloads.md) |
| Checked exact examples | [Golden vectors](67-g2-durable-golden-vectors.md) |
| Fault cases, restart/replay and incident boundaries | [Recovery cut matrix](68-g2-binary-recovery-cases.md) |
| Safe file I/O, file contracts and qualification | [Provider corridor and acceptance](69-g2-binary-provider-qualification.md) |
 
D1 refines, not replaces, the existing [F1 envelope](../design/23-durable-file-envelope-draft.md), [CV1 encoding](../design/22-canonical-value-profile-draft.md) and [terminal-outcome decisions](56-terminal-outcome-and-wal-decision-format.md). All durable-write sequences use one fenced writer with typed file barriers. Reject unknown version/kind/required flag before writing; do not guess an encoding from shape. Keep actual source/profile approval behind feature gates. Any conflicting earlier binary placeholder is superseded only for this synthetic D1 candidate. Byte widths are format representation, not hidden product/digit ceilings.
 
## Registry at a glance
- F1 remains a 64-byte header and 16-byte frame prefix; scope and cryptography of protected P1 separate. Required bit 0 = protected P1 (not accepted by D1); bit 1 = AbortEvidenceV1 required for D1 WAL; bit 2 = OutcomeCheckpointV1 required for D1 manifests and outcome objects. Other required or optional flags and unknown frame flags reject in this candidate. Payload families do not share arbitrary global extension flags.
- New candidate envelope magic SDBOUT01 and frame 0x0004 make a recoverable checkpoint's outcome/expiry window explicit. Existing WAL kinds 0x0010–0x0015 remain in the same registry. D1 Manifest can point to the typed outcome snapshot or declare a constrained genesis-only absence; earlier readers reject the new required bit, never reinterpret a future namespace.
- Lexical metadata never changes typed equality. Physical object digest, manifest payload digest, batch digest, canonical value and authorized receipt digest are distinct. Hashes use explicitly named preimages. Authority slots contain descriptor digest and store identity but are not authorization tokens.
- The entry point accepts no partial record as a durable outcome. A finished generated fixture can prove a byte-level example correct, not that actual OS/device obeys the write barrier. Safe Rust, provider and independent physical crash qualification remain release gates.

References: [SHA-256 standard](https://csrc.nist.gov/pubs/fips/180-4/upd1/final) and [CRC32C reference](https://www.rfc-editor.org/rfc/rfc3720). These specify primitives, not SamuelDB's candidate formats.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L21: literal candidate | Review context |
| Does not own | L20: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L20: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L16: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L16: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L16: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L16: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L19: literal candidate | Review context |
| Errors | L16: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L1: G2-D1: byte-exact durable format candidate | Review section |
| Compatibility | L16: literal candidate | Review context |
| Observability | L21: literal candidate | Review context |
| Testing | L22: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L16: literal candidate | Review context |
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


## Revision 159 — G2-D1/D1C durable candidate reconciliation

The common container layout is not a common admitted payload semantics or evidence grade.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [74-d1c-semantic-vectors.md](74-d1c-semantic-vectors.md).

**REQ-D03A0C347CDD72CA0262-R159-01.** The G2 entry point MUST keep verified bootstrap mode, required profile and store identity bound to every decoded object; G1-V and later protected profiles cannot inherit durable evidence.

**TEST-D03A0C347CDD72CA0262-R159-01 (NotRun; verifies REQ-D03A0C347CDD72CA0262-R159-01).** NotRun: load a valid detached F1 object without matching bootstrap and manifest. Structural checks may pass; durable authority and typed D1C replay remain unavailable.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional local synthetic mode-3 extension, not a mode-1/2 reinterpretation or active registry freeze. It has an independent allocation proof corridor; logical rows, create request, and G1-V stay unchanged.

Controlling design references: [23-durable-file-envelope-draft.md](../design/23-durable-file-envelope-draft.md) · [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md).

**REQ-D03A0C347CDD72CA0262-R160-01.** A documented reader MUST reject mode/profile mismatch without fallback, including same envelope version with missing required feature bit.

**TEST-D03A0C347CDD72CA0262-R160-01 (NotRun; verifies REQ-D03A0C347CDD72CA0262-R160-01).** NotRun: Request writable mode 3 with verified mode-2 bootstrap. Refuse before writer acquisition; compare older bytes unchanged; test a genuine mode-3 candidate separately.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
