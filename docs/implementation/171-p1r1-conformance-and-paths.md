---
document_id: "SDB-DOC-4960909944917A17D403"
title: "P1R1 conformance and planned files"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/171-p1r1-conformance-and-paths"
contract_level: 3
design_path: "docs/implementation/171-p1r1-conformance-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4960909944917A17D403-R163-01"]
test_ids: ["TEST-4960909944917A17D403-R163-01"]
referenced_requirement_ids: []
prior_document_sha256: "5176cf5a5c4648ef616fb84371b275c37bd302f0efc8e707862f982bc7984d10"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "335d7845ad16ff00789668f70909144af14b9d8b14ef576833b4557a9a3af0c6"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-4960909944917A17D403-R163-01","test":"TEST-4960909944917A17D403-R163-01","status":"NotRun"}]
---

# P1R1 conformance and planned files

**Revision 086:** [Governance handoff](417-r086-optional-profile-implementation-handoff.md#governance) requires live scope and verification evidence without enabling writable P1R1.

**Revision 072:** [Rewrap run crash fixtures](../../tests/fault/protected_storage.contract.md) cover lost CAS/progress reply, a third key activation and an old snapshot blocking retirement.

**Design, not a provider assessment.** Independently check nonce and framing bytes, canonical context equality, adversarial corruption handling and committed reference closure before enabling any provider. Run official RFC vectors and full layout goldens with an independent reviewed implementation at qualification. Verify CSPRNG and dependency closure on every target claimed safe. No production keys belong in tests or this ZIP.

| Case | Interruption or input | Expected outcome |
|---|---|---|
| P01 | Ordinal 0x0102030405060708 | Nonce 000000000102030405060708; independent vector. |
| P02 | Identical immutable header/frame prefix; rewrap KEK K1→K2 | Byte-for-byte identical ciphertext object/AAD, different committed wrapper context. |
| P03 | Ciphertext prefix, tag, scope or slot changed | No decoder exposure; no search for another key. |
| P04 | K1 wrap prepared; rotate K2 before final protected commit | Stale epoch rejects; no zero-key/plaintext downgrade. |
| P05 | K2 wrapper staged but crash before CAS; or CAS committed but response lost | Old authorized wrapper remains usable in former case; resolve exact successor in latter. |
| P06 | Concurrent archive cut and object supersession | Archive contains exact pinned objects, not latest versions. |
| P07 | Only N−1 archive wraps verified | No asserted successful backup or restorable publication. |
| P08 | Restore lease races authority retirement closure | Lease-first blocks closure; closure-first blocks new lease. |
| P09 | Provider destroy response lost | DestroyPending/indeterminate; no destruction receipt invented. |
| P10 | Return earlier valid signed manifest as latest | Reject live open; named isolated historical cut is a separate authorized case. |
| P11 | Abort or crash after encryption invocation | No new encryption under old object DEK+ordinal; use fresh key/object. |
| P12 | Valid authority points to missing winning protected WAL prefix | Refuse live readiness; do not choose older state. |

Runtime fault rehearsal must cover failed storage sync/directory barrier, loss of authority reply before/after CAS, alias substitution, epoch exhaustion, VM replay with stale memory/fence, stale audit output, provider context transplantation, lease/reclamation race, interrupted backup publication and malicious restored grants. Zero disagreements allowed with the declared API and independent oracle. Distinguish checked design examples from unrun provider qualification and real recovery drills.

| Planned Rust path | Owner | Companion and responsibility |
|---|---|---|
| `crates/samueldb-storage-native/src/protected_frame.rs` | storage-native | [Sibling contract](../../crates/samueldb-storage-native/src/protected_frame.contract.md). Bind protected header/prefix, nonce, tag and independent authority; release no plaintext before AEAD acceptance. |
| `crates/samueldb-security/src/key_registry.rs` | security | [Sibling contract](../../crates/samueldb-security/src/key_registry.contract.md). Control context-bound wrapping records, immutable identity, key lifecycle and scoped retirement leases. |
| `crates/samueldb-recovery/src/protected_authority.rs` | recovery | [Sibling contract](../../crates/samueldb-recovery/src/protected_authority.contract.md). Reconcile current protected root, authenticated bootstrap, exact WAL frontier and external freshness decision. |
| `crates/samueldb-backup/src/protected_cut.rs` | backup | [Sibling contract](../../crates/samueldb-backup/src/protected_cut.contract.md). Pin exact cut and membership, construct and verify independent archive wrappers, and verify isolated read-only restore. |
| `tests/fault/protected_storage.rs` | testkit | [Sibling contract](../../tests/fault/protected_storage.contract.md). Replay P1R1 frame, barrier, provider and custody fault scenarios with independent known answers. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L24: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L24: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L7: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L24: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L24: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L24: literal candidate | Review context |
| Recovery | L24: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L24: literal candidate | Review context |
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


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Add prospective protected-ID1 conformance rows independent of P-series legacy cases (no replacement or renumbering): authenticated complete allocation ledger and exact original scope with equal-row negative control; absent/stale authority distinct from structural validity; scoped custody unavailable versus matching authorized read-only archive inspection; separate current/physical/fault/provider qualification; same original-key uncertainty with no new ID. Existing P1R1/legacy cases remain unchanged. Record design readiness, arithmetic/golden/reference observations, static graph, actual provider test and physical failure result independently. No new format, cryptography or active provider selected.

Controlling design references: [168-p1r1-protected-object-format.md](168-p1r1-protected-object-format.md) · [169-p1r1-key-registry-and-rotation.md](169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md) · [204-p011-protected-bootstrap-byte-registry.md](204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](214-p012-protected-wal-frontier.md) · [254-p018-portable-protected-backup.md](254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [recovery.contract.md](../../crates/samueldb-testkit/src/recovery.contract.md).

**REQ-4960909944917A17D403-R163-01.** MUST track each protected strong-ID fixture by separately admitted profile, current authority, allocation coverage and actual observation class; no D4/D5 claim merely from planned tests.

**TEST-4960909944917A17D403-R163-01 (NotRun; verifies REQ-4960909944917A17D403-R163-01).** Proposed NotRun: compare legacy P12 reference pass with strong-ID expected reserve coverage omitted and no selected protected graph; candidate remains blocked/NotRun despite legacy success.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
