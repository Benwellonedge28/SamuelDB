---
document_id: "SDB-DOC-B7B33F80860A5C7096DE"
title: "Compatibility and conformance acceptance cases"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/CONFORMANCE-CASES"
contract_level: 1
design_path: "docs/ci-cd/CONFORMANCE-CASES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "4fb923f025355e4f99c9dc1b67f15a014c521d6c7c0da3cd25b98500c52d24a4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "141bcf1a0b5a4b5276ebc87765c26f7612f40f8e0bcb104e1c9de5d1c1e7c14b"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Compatibility and conformance acceptance cases

**Revision 137 · design only · NotRun.** One documentary acceptance case for each original control. Paired controls use synthetic state and do not involve an actual GitHub run, target, publish channel or credential. Read [evidence custody and inter-workflow cases](ACCEPTANCE.md).

## CASE-CFM-001

[Controlling requirement CFM-001](CONFORMANCE.md#cfm-001). **NotRun.**

- **Paired fixture:** Admitted earlier reader A and candidate writer B claim only backward read of Integer key 5 and Decimal 12.30; remove A's admission record in the negative.
- **Expected observations:** Both admitted records make the directed cell eligible for comparison; without A the cell is Unqualified even if B self-round-trips.
- **Reviewer evidence:** Retain revision, target, profile, generation and direction tuples; no unrelated write or downgrade result.

## CASE-CFM-002

[Controlling requirement CFM-002](CONFORMANCE.md#cfm-002). **NotRun.**

- **Paired fixture:** Independent ledger pins Integer 1 golden 03 02 01 01 before observation; replace last expected byte with 02 but retain ledger digest.
- **Expected observations:** Original bytes can match; the altered golden fails provenance even if implementation output independently becomes 02.
- **Reviewer evidence:** Retain expected pre-observation digest and observed digest; keep the original immutable golden.

## CASE-CFM-003

[Controlling requirement CFM-003](CONFORMANCE.md#cfm-003). **NotRun.**

- **Paired fixture:** G1-V Integer -256 bytes 03 03 02 01 00; replace only sign 02 with 01.
- **Expected observations:** Both decode canonically through byte five, to -256 and +256 respectively. The second fails a negative-256 expectation by exact identity, not malformedness.
- **Reviewer evidence:** Retain exact Integer tags, signed values, bytes and EOF; no composite qualification.

## CASE-CFM-004

[Controlling requirement CFM-004](CONFORMANCE.md#cfm-004). **NotRun.**

- **Paired fixture:** Admitted Integer +256 bytes 03 03 01 01 00; replace minimal length 03 with equivalent 83 00.
- **Expected observations:** Original decodes to +256; nonminimal unsigned length is refused, never normalized to the same Integer.
- **Reviewer evidence:** Capture authorized byte delta and zero retained typed result from refusal.

## CASE-CFM-005

[Controlling requirement CFM-005](CONFORMANCE.md#cfm-005). **NotRun.**

- **Paired fixture:** Structural Castagnoli fixture ASCII 123456789 with trailer 83 92 06 E3; mutate last character to 8 and recompute CRC but supply no protected-owner evidence.
- **Expected observations:** Original matches e3069283; new payload and correct CRC can satisfy structural checking but cannot establish protected trust.
- **Reviewer evidence:** Separate structural and protected verdicts with zero protected opening; fixture is not an authenticated envelope.

## CASE-CFM-006

[Controlling requirement CFM-006](CONFORMANCE.md#cfm-006). **NotRun.**

- **Paired fixture:** Synthetic D1C Store.meta mode byte 2 at offset 56, mask 7 and matched cut; negative removes matched-store binding leaving all bytes untouched.
- **Expected observations:** Bound fixture selects D1C only; detached fixture permits structural validation only, with no typed opening or D1 fallback.
- **Reviewer evidence:** Retain selected-mode evidence and zero typed opener invocations under detachment.

## CASE-CFM-007

[Controlling requirement CFM-007](CONFORMANCE.md#cfm-007). **NotRun.**

- **Paired fixture:** Approved old-consumer alias amount resolves to field 41 and exact nullable Decimal projection; point only the alias to 42 with an equal descriptor.
- **Expected observations:** Original can satisfy pinned alias and stable-ID obligations; 42 refuses compatibility despite equal spelling and type.
- **Reviewer evidence:** Retain before and after resolution identities and no catalog publication by preflight.

## CASE-CFM-008

[Controlling requirement CFM-008](CONFORMANCE.md#cfm-008). **NotRun.**

- **Paired fixture:** Independently qualified old SDK loses acknowledgment of one completed mutation and retries same scoped identity; change only retry feature edition to an unsupported newer edition.
- **Expected observations:** Old retry resolves original terminal result without additional effect; unsupported edition refuses before dispatch.
- **Reviewer evidence:** Retain exact envelopes, original scoped receipt and dispatch/effect counts; redact live identifiers.

## CASE-CFM-009

[Controlling requirement CFM-009](CONFORMANCE.md#cfm-009). **NotRun.**

- **Paired fixture:** Fixture edition authorizes optional opaque extension x with bytes AA 55; mark only x unknown-required in the negative semantic read.
- **Expected observations:** Optional opaque carry keeps exact bytes and lineage without typed interpretation; unknown-required semantic admission refuses without rewriting the marker.
- **Reviewer evidence:** Retain byte digests and distinct direction decisions; no typed or writable compatibility inferred.

## CASE-CFM-010

[Controlling requirement CFM-010](CONFORMANCE.md#cfm-010). **NotRun.**

- **Paired fixture:** Two separately qualified logical carriers represent Decimal (123,-1) with display scale 2 outside value identity; replace candidate tagged value only with Rational 123/10.
- **Expected observations:** Same Decimal identity and presentation qualify regardless of different physical layouts; equal rational magnitude and rendering do not match tagged identity.
- **Reviewer evidence:** Retain separate type, exact pair, display and format evidence; no implicit coercion.

## CASE-CFM-011

[Controlling requirement CFM-011](CONFORMANCE.md#cfm-011). **NotRun.**

- **Paired fixture:** Identical malformed CV1 bytes under sufficient budget; negative removes only admitted scope grant.
- **Expected observations:** Authorized input reaches canonical validation and returns malformed; denied input stops at scope without protected byte inspection.
- **Reviewer evidence:** Save sanitized classes and zero protected work/provider calls on denial; no payload leakage.

## CASE-CFM-012

[Controlling requirement CFM-012](CONFORMANCE.md#cfm-012). **NotRun.**

- **Paired fixture:** Shadow maps field 7 Integer 48 to same exact type with source cut and terminal evidence; change only activation expected owner generation from current 20 to stale 19.
- **Expected observations:** Validated shadow with matching generation may proceed through owner-qualified CAS; stale generation blocks activation without invalidating the independent shadow result.
- **Reviewer evidence:** Save preflight and CAS independently; negative retains old active writer, no successor generation or receipt.

## CASE-CFM-013

[Controlling requirement CFM-013](CONFORMANCE.md#cfm-013). **NotRun.**

- **Paired fixture:** Fenced rollback witness preserves new acknowledged Decimal 12.5 and exact original receipt; change only old target domain from Decimal to Integer.
- **Expected observations:** Exact typed representation makes typing eligibility possible only in first case; Integer cannot represent 12.5 exactly and blocks rollback qualification.
- **Reviewer evidence:** Retain old-reader type and receipt mapping; no rounding, rewind or old-writer activation.

## CASE-CFM-014

[Controlling requirement CFM-014](CONFORMANCE.md#cfm-014). **NotRun.**

- **Paired fixture:** Pre-cut K=7 and an acknowledged fenced post-cut E8 sets K=8; omit only E8 from retained rollback witness.
- **Expected observations:** Complete mapped history reconstructs K=8; omission reconstructs K=7 and blocks rollback despite equal pre-cut checksums.
- **Reviewer evidence:** Retain E8 ordering, scoped receipt and independent reconstructed result/no external replay or activation.

## CASE-CFM-015

[Controlling requirement CFM-015](CONFORMANCE.md#cfm-015). **NotRun.**

- **Paired fixture:** Qualified QDATA1 sample attaches its declared ordered identity to two otherwise identical measurements; change only one required lineage reference to absent while retaining measurement data digest.
- **Expected observations:** Complete typed identity survives; missing mandatory provenance refuses typed import even when raw measurement digest agrees.
- **Reviewer evidence:** Retain typed versus opaque verdicts, digest and zero simulator/device invocations.

## CASE-CFM-016

[Controlling requirement CFM-016](CONFORMANCE.md#cfm-016). **NotRun.**

- **Paired fixture:** Use one admitted SQL0 SELECT golden with fixture catalog, bound values and ordered expected results; append one unsupported mutation statement.
- **Expected observations:** Exact single statement returns the golden sequence; appended operation fails the qualified EOF and does not dispatch the read prefix.
- **Reviewer evidence:** Save golden ID, edition and sanitized dispatch counts; no writable or protocol parity inferred.

## CASE-CFM-017

[Controlling requirement CFM-017](CONFORMANCE.md#cfm-017). **NotRun.**

- **Paired fixture:** Admitted targets A and B decode the same immutable Integer -256 golden and reject its predefined trailing-byte control; replace B's fingerprint with an unqualified one only.
- **Expected observations:** Original distinct named targets may prove stable exact identity and refusal; replacement cannot prove named portability even if bytes and verdict are unchanged.
- **Reviewer evidence:** Retain compile/target/profile fingerprints and oracle/negative references; no durability or FFI claim.

## CASE-CFM-018

[Controlling requirement CFM-018](CONFORMANCE.md#cfm-018). **NotRun.**

- **Paired fixture:** Evidence E holds input and observed digests, versioned independent oracle, scope and separate reviewer; remove only reviewer while leaving green orchestration report.
- **Expected observations:** Complete E is reviewable, not authorization; missing reviewer blocks evidence and scheduler green cannot convert a NotRun runtime result to pass.
- **Reviewer evidence:** Record fixture manifests and scoped decisions without protected bytes or claimed runtime status.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L89: literal candidate | Review context |
| Scope | L11: literal candidate | Review context |
| Ownership | L41: literal candidate | Review context |
| Does not own | L34: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L34: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L18: literal candidate | Review context |
| Behaviour | L137: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L57: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L90: literal candidate | Review context |
| Resource safety | L89: literal candidate | Review context |
| Security | L35: literal candidate | Review context |
| Privacy | L67: literal candidate | Review context |
| Errors | L35: literal candidate | Review context |
| Reliability | L65: literal candidate | Review context |
| Recovery | L65: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L26: literal candidate | Review context |
| Compatibility | L1: Compatibility and conformance acceptance cases | Review section |
| Extensibility | L73: literal candidate | Review context |
| Configuration | L11: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | L65: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: Compatibility and conformance acceptance cases | Review section |
| Implementation plan | L97: literal candidate | Review context |
| Acceptance criteria | L1: Compatibility and conformance acceptance cases | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | L11: literal candidate | Review context |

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
