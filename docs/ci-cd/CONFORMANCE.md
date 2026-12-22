---
document_id: "SDB-DOC-B05BD893C4A2B7CB5653"
title: "Compatibility and conformance"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/CONFORMANCE"
contract_level: 1
design_path: "docs/ci-cd/CONFORMANCE.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B05BD893C4A2B7CB5653-1AE73AFD86"]
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "bf7a593f5cc5a2ad91dd2e06f42923b72dd4bd3f4f0c327348dec5917d687578"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a3458416221863db8fbc37b1c487db43e0fbf8aa2de254fd9dd19f143caf4809"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Compatibility and conformance

**Revision 136 · design only · NotRun.** Scope: test.yml, with acceptance consumed by check.yml and release.yml. These are contract requirements for future workflow implementation, not executable job definitions. See [workflow topology](PIPELINE.md) for events, required check ownership, and enablement order.

## CFM-001

**Qualified baseline pair.**

- **Input:** A candidate proposes compatibility with an earlier release or schema edition
- **Required behavior:** The fixture manifest MUST name exact baseline and candidate revisions plus both admitted profile editions, codec/storage generations, target qualification and read/write/opaque direction; enumerate only promised operations, preserving independent defaults and denials from 329-r049-schema-and-interchange-contract.md.
- **Evidence or refusal:** Return matrix cells with both immutable inputs and observed references. Missing earlier admitted evidence is NotRun or Unqualified, never backward compatibility inferred from current self-round-trip.

## CFM-002

**Oracle provenance.**

- **Input:** A golden, semantic digest or expected refusal enters a fixture manifest
- **Required behavior:** Record fixture source/provenance, independent oracle method and version, expected bytes or typed outcome, and digest of that expected artifact before collecting candidate output; version deliberate expectation changes separately per 27-portability-conformance-and-vectors.md.
- **Evidence or refusal:** A candidate-produced round trip cannot be its only oracle. Missing oracle provenance, modified expected digest or accidental overwrite is a conformance blocker.

## CFM-003

**Cv1 exact wide vector.**

- **Input:** Reviewing the first G1-V scalar harness or typed D1C value subset under 87-g1v-resources-errors-and-cv1.md and 73-d1c-rows-keys-and-reads.md
- **Required behavior:** Compare independent literal CV1 fixtures in raw bytes and decoded typed identity: Integer −256 as 03 03 02 01 00, Decimal 12.30 as 04 08 03 02 01 7B 03 02 02 01 with scale outside value bytes, and declared typed row fixture by exact ordered slot count.
- **Evidence or refusal:** Retain expected versus observed bytes, logical pair/context and exact EOF/role. Matching displays, approximate numerical equality or arbitrary CV1-composite acceptance are not this pass.

## CFM-004

**Cv1 adversarial byte delta.**

- **Input:** Candidate decoder accepts the associated valid canonical fixture
- **Required behavior:** Change one dimension at a time: redundant sign/magnitude, nonminimal length, truncated nested span, valid scalar with trailing byte, or wrong descriptor slot. Record admitted inspection grant so unexamined bytes cannot be declared malformed.
- **Evidence or refusal:** Require typed refusal and zero retained typed output, without meaningful bytes from protected denial. Missing negative or successful silent normalization blocks the affected decoder claim.

## CFM-005

**Structural vs protected fixture.**

- **Input:** F1 or separately qualified protected mode is considered under 20-format-and-wire-registries.md and 61-release-readiness-and-open-provider-gates.md
- **Required behavior:** Preserve verified expected stored prefix/payload/trailer, including CRC32C reference e3069283 for ASCII 123456789; separately mutate a covered byte then compare both unchanged and recomputed CRC variants, requiring independent authentic/protected evidence where selected.
- **Evidence or refusal:** Record structural verdict separately from owner/authenticated decision. A recomputed CRC or plausible inner CV1 must never qualify trusted protected bytes, and synthetic plaintext controls cannot stand in for authenticated fixture evidence.

## CFM-006

**Bootstrap mode isolation.**

- **Input:** Mode-specific D1 and synthetic D1C fixture pair under 70-d1c-typed-embedded-profile.md
- **Required behavior:** Pin exact Store.meta bytes, CRC, required mask and authorized mode/cut for each baseline. Execute wrong-mode/detached/unknown-required negative controls even when inner payload is valid CV1; verify no alternative mode dispatch or recovery authority.
- **Evidence or refusal:** Retain observed selected mode and zero typed/provider opening on denied controls. Passing structural checks or editing fixture mode bits does not qualify in-place format migration.

## CFM-007

**Schema consumer obligation.**

- **Input:** A metadata rename, projection or descriptor migration claims known-reader compatibility under 329-r049-schema-and-interchange-contract.md
- **Required behavior:** Freeze consumer edition, exact name or stable-ID access, namespace, required target ID and ordered exact field/type/nullability projection. Exercise stable ID and separately qualified alias cases; same spelling resolving to another ID must refuse.
- **Evidence or refusal:** Capture preflight and committed-generation evidence separately. Without matching scoped obligation record ExplicitMigrationRequired or Unknown, never infer compatibility from parse success or label.

## CFM-008

**Old sdk outcome contract.**

- **Input:** A retained older machine/SDK profile claims mutation parity under 329-r049 and 353-r052-durable-client-compatibility.md
- **Required behavior:** Check baseline-specific codec, required/optional fields, terminal status and retry semantics; inject lost acknowledgement and resolve through original scoped identity, with unsupported newer request refusing before effect dispatch.
- **Evidence or refusal:** Save exact old/new envelopes and observed mutation count/original terminal identity. A current encoder under old label, extra mutation, narrowed status or silent retry is a blocking compatibility failure.

## CFM-009

**Unknown fields direction.**

- **Input:** Format evolves required or advisory fields, or qualified opaque forwarding is claimed
- **Required behavior:** Separate semantic old-reader/new-writer and new-reader/old-writer from authorized opaque carriage. Probe unknown required, optional retained byte content with mandatory lineage, and unsupported read-forward direction according to admitted edition in 20-format-and-wire-registries.md.
- **Evidence or refusal:** Unknown required cannot become optional; any authorized opaque forwarding must preserve the promised original content/context. Successful carry is not typed validation, interpretation, or write compatibility.

## CFM-010

**Logical exactness not wire layout.**

- **Input:** A new carrier/provider promises same logical numerical result despite a different internal layout
- **Required behavior:** Compare semantic digest, typed width, exact rounding status and declared provenance with independent rationals/integers or golden vectors plus distinct format bytes where promised. Include Decimal display scale separation and Text/Bytes with identical payload as negative coercion controls.
- **Evidence or refusal:** Capture source/target format and admitted type roles. Changed exactness, silent rounding, or equal display with changed tagged identity blocks equivalence; arbitrary wire identity is not required unless explicitly promised.

## CFM-011

**Scope denial parity.**

- **Input:** Two baselines claim equivalent validation and error behavior across authorized profiles
- **Required behavior:** Use same authorized malformed/underbudget inputs, then wrong-scope equivalents; preserve outer scope refusal before protected inspection, resource refusal before unexamined content claims, and exact type/canonical result only for admitted input.
- **Evidence or refusal:** Store sanitized status, work/provider call counts and no mutation/ownership-transfer evidence, not protected payload or existence details. A pass on authorized-only positive behavior is insufficient.

## CFM-012

**Precut shadow separation.**

- **Input:** A typed/storage migration reaches staged target validation under 11-backup-migration-ops.md and 260-p060-sdl-schema-migration-dsl.md
- **Required behavior:** Pin source/target encoding and schema IDs, stable field mapping, approved exact conversions, source cut and terminal receipt obligations. Compare validated shadow target bidirectionally where claimed before owner CAS; inject interruption after validation but before cutover.
- **Evidence or refusal:** Record preview and activation as distinct stages. A clean shadow check supplies no writer authority; stale expected version, inexact mapping or partial terminal evidence blocks positive cutover claim.

## CFM-013

**Rollback type preservation.**

- **Input:** Proposed rollback of an independently verified format/schema cutover
- **Required behavior:** Retain original admitted reader and target baseline evidence, exact mapping direction and all acknowledged post-cut typed mutations and receipt identities through a fenced rollback witness. Prove old/successor interpretation preserves each where rollback is claimed; do not unfreeze old writer or rewind catalogs by assertion.
- **Evidence or refusal:** If new values cannot map exactly or if required history/protected metadata is missing, mark rollback disallowed for those baselines; coordinate only qualified successor migration through governing owner. Conformance report never authorizes an operational rollback.

## CFM-014

**Rollback negative acknowledgement.**

- **Input:** Rollback compatibility is proposed based on an older coherent snapshot
- **Required behavior:** Inject one valid acknowledged post-cut change not present in the snapshot and observe expected rollback refusal until exact replay/mapping and terminal evidence qualify. Keep old and successor scope/epoch distinct.
- **Evidence or refusal:** Equal pre-cut checksums or row counts are insufficient; missing retained post-cut event is blocking. Preserve candidate refusal and approved-scope evidence without replaying externally.

## CFM-015

**Archive role negative.**

- **Input:** Testing SCI-OBS1, QDATA1, WAVE1 or other typed scientific carrier interop under 302/303/304 profile docs
- **Required behavior:** Separate exact typed role/metadata survival and approved opaque carriage. Verify ordered wires/ticks or calibration/measurement lineage through authorized fixtures; substitute equal-data payload with changed role or absent mandatory provenance.
- **Evidence or refusal:** Retain typed oracle, byte oracle where promised and zero simulator/device invocation. Valid digest with missing role or typing remains insufficient, and opaque pass does not qualify execution or a typed import.

## CFM-016

**Query language conformance edge.**

- **Input:** A baseline/candidate both advertise SQL0 or a separately qualified SDL edition
- **Required behavior:** Pin exact grammar, parameter/projection/typed semantics and qualified EOF. Positive parse and matching ordered results are distinct; inject unsupported mutation or newer syntax under older profile and ensure no execution of valid prefix. Follow 100-sql0-goldens-and-conformance.md and 109-sdl-evolution-and-conformance.md.
- **Evidence or refusal:** Retain sanitized accepted edition/operation, output and refusal/dispatch count. Optional read-language parity does not certify protocol, storage or writable behavior.

## CFM-017

**Cross target repeatability.**

- **Input:** Exact codec or typed comparison claims qualified target portability
- **Required behavior:** Run named independently qualified target/profile contexts using the same immutable seed/golden inputs and compare canonical bytes, ordered values and refusal classes. Record compiler/target/profile fingerprints and independent oracle; unsupported target must not be silently excluded.
- **Evidence or refusal:** Divergent bytes/order or a skipped target blocks stated portability scope; matching outputs do not automatically prove device durability, proof of no FFI or other gates.

## CFM-018

**Reviewable evidence record.**

- **Input:** A conformance bundle is supplied to CI release review
- **Required behavior:** Retain source/target/profile/capability context, exact input/golden and observed artifact digests, scoped negative observations, owner/reviewer and run outcome whether passed, failed, skipped, unsupported or unrun. Apply independently scoped gate mapping from 61-release-readiness-and-open-provider-gates.md; redact sensitive bytes from general logs.
- **Evidence or refusal:** Independent review or distinct oracle evidence missing cannot be replaced by green orchestration, a source ZIP hash or synthetic self-test. None of these documentary worksheets claims a run occurred.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L87: literal candidate | Review context |
| Scope | L7: literal candidate | Review context |
| Ownership | L43: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L11: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | L26: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L55: literal candidate | Review context |
| Concurrency | L47: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L50: literal candidate | Review context |
| Security | L43: literal candidate | Review context |
| Privacy | L146: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Reliability | L66: literal candidate | Review context |
| Recovery | L50: literal candidate | Review context |
| Persistence | L10: literal candidate | Review context |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L1: Compatibility and conformance | Review section |
| Extensibility | L41: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | L41: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L10: literal candidate | Review context |
| Implementation plan | L99: literal candidate | Review context |
| Acceptance criteria | L17: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
| Design decisions | L43: literal candidate | Review context |
| Risks | L67: literal candidate | Review context |
| Open issues | L11: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | L10: literal candidate | Review context |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B05BD893C4A2B7CB5653-1AE73AFD86 | 10 | normative_line |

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
