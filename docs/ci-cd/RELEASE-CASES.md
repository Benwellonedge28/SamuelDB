---
document_id: "SDB-DOC-266B338D2C6107E29FD6"
title: "Release packaging and publication acceptance cases"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/RELEASE-CASES"
contract_level: 1
design_path: "docs/ci-cd/RELEASE-CASES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P100"]
prior_document_sha256: "d3ac0e7cb851c008db7631c82dbb0c0a521d152ff9b4382fde437f2a2eac29a0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "61819483aabe6abf31858b35161b5f8d95453e86e3f3faa1d9348b52b694d55b"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Release packaging and publication acceptance cases

**Revision 137 · design only · NotRun.** One documentary acceptance case for each original control. Paired controls use synthetic state and do not involve an actual GitHub run, target, publish channel or credential. Read [evidence custody and inter-workflow cases](ACCEPTANCE.md).

## CASE-REL-001

[Controlling requirement REL-001](RELEASE.md#rel-001). **NotRun.**

- **Paired fixture:** Synthetic document ZIP Z with only approved Markdown and structural verification; control requests design-package check, negative changes requested promotion to product release while keeping same evidence.
- **Expected observations:** Control may record DesignPackageChecked only; negative blocks the product claim and cannot count ZIP checks or NotRun sheets as runtime readiness.
- **Reviewer evidence:** NotRun; reviewer keeps candidate-kind decision table, source Z inventory and zero build-promotion/publish actions.

## CASE-REL-002

[Controlling requirement REL-002](RELEASE.md#rel-002). **NotRun.**

- **Paired fixture:** Control freezes source commit A/tree T, pinned baseline blob B and staged inventory I before packaging; negative advances branch alias to commit A2 after approved source pin while the build tries to consume the alias.
- **Expected observations:** Control receipts bind A/T/B/I exactly; negative detects A2 drift before counting artifact, and does not reinterpret B or worktree as approved new source.
- **Reviewer evidence:** NotRun; reviewer keeps immutable input digests and builder input-resolution trace, with no candidate approval for drifted source.

## CASE-REL-003

[Controlling requirement REL-003](RELEASE.md#rel-003). **NotRun.**

- **Paired fixture:** Approved synthetic local target tuple T has sealed feature list containing only its named profile; negative adds an indirectly resolved unqualified optional protected/replicated feature through dependency configuration.
- **Expected observations:** Control matches reviewed resolved closure; negative entirely refuses the unapproved tuple, even if top-level requested feature list unchanged, and does not pick prior/alternate backend.
- **Reviewer evidence:** NotRun; reviewer retains independent expected feature closure versus actual resolved list and zero promoted candidate for mismatched tuple.

## CASE-REL-004

[Controlling requirement REL-004](RELEASE.md#rel-004). **NotRun.**

- **Paired fixture:** Control effective synthetic build closure is completely reviewed; negative changes one planned build-script output to unreviewed native linkage while ordinary source lint result stays green.
- **Expected observations:** Control may establish its P-SAFE closure evidence only when all transitive paths verified; negative blocks countable release and cannot use source-only lint to waive generated/linking evidence.
- **Reviewer evidence:** NotRun; reviewer keeps expected closure graph, actual linkage classification, allowed source manifest and no publication evidence.

## CASE-REL-005

[Controlling requirement REL-005](RELEASE.md#rel-005). **NotRun.**

- **Paired fixture:** Authorized candidate records exact lock, compiler, checked flags and pinned action/environment snapshot X; negative changes only one resolved build image identity to X2 after owner review.
- **Expected observations:** Control build identity matches pinned inputs; negative cannot contribute to original candidate even if source and output appear equal. New review would be required; no implicit reapproval.
- **Reviewer evidence:** NotRun; reviewer retains exact input-toolchain digests and comparison, with no candidate name advanced for changed snapshot.

## CASE-REL-006

[Controlling requirement REL-006](RELEASE.md#rel-006). **NotRun.**

- **Paired fixture:** Untrusted PR build control uses isolated no-publishing/no-signing grant and treats test-output files as data; negative adds a privileged publishing capability to that job context.
- **Expected observations:** Control isolated test may emit scoped experimental evidence; negative invalidates evidence and cannot proceed into trusted publication or exercise the granted power.
- **Reviewer evidence:** NotRun; reviewer inspects independent permissions/effect ledger with mock no-secret sentinel, zero credential access, zero external publishing.

## CASE-REL-007

[Controlling requirement REL-007](RELEASE.md#rel-007). **NotRun.**

- **Paired fixture:** Privately stage known two-file candidate A under exclusive namespace with exact inventory and final sealed manifest; negative loses final manifest write after both staged files become readable.
- **Expected observations:** Control accepts complete immutable staging identity but not published status; negative leaves private incomplete candidate and never guesses latest artifact from visible files.
- **Reviewer evidence:** NotRun; reviewer keeps expected membership and stage/file creation trace, no promotion or read by publication consumer in incomplete case.

## CASE-REL-008

[Controlling requirement REL-008](RELEASE.md#rel-008). **NotRun.**

- **Paired fixture:** Expected regular output set is docs/A.md and docs/B.md; negative replaces B with docs/a.md preserving member count and approximate size.
- **Expected observations:** Control hashes ordered approved inventory and archive; negative flags case alias/missing exact member and refuses before publishing. No repair can make the existing digest approved.
- **Reviewer evidence:** NotRun; reviewer compares safe member inventory, digest and exactly which role missing; reject source/archive mutation and publication.

## CASE-REL-009

[Controlling requirement REL-009](RELEASE.md#rel-009). **NotRun.**

- **Paired fixture:** Given same approved sorted Markdown set and normalized metadata, control independent deterministic design ZIP matches exact pinned compressor bytes; negative changes compressor implementation/version while extracted member digests still match.
- **Expected observations:** Control verifies exact bytes for that toolchain; negative may establish equal normalized inventory only, not byte reproducibility or P100 closure.
- **Reviewer evidence:** NotRun; reviewer retains compressor/toolchain IDs, metadata summary, exact archive and member digests, no executable output or runtime claim.

## CASE-REL-010

[Controlling requirement REL-010](RELEASE.md#rel-010). **NotRun.**

- **Paired fixture:** Qualified future product-package fixture gives exact shipped files and approved compressed-pack parameters; negative changes one deterministic packaging metadata value, preserving all uncompressed file bytes.
- **Expected observations:** Control eligible package digest matches independently expected output; negative differs by archive digest and cannot retain prior identity or attestation. Product status is hypothetical.
- **Reviewer evidence:** NotRun; reviewer preserves exact artifact and per-file hash comparison, normalized packaging metadata and no signature reuse or publication.

## CASE-REL-011

[Controlling requirement REL-011](RELEASE.md#rel-011). **NotRun.**

- **Paired fixture:** Control second build starts clean by distinct qualification context using same immutable inputs; negative substitutes downloading/re-hashing first output as second build evidence.
- **Expected observations:** Control confirms independent rebuild if exact digests match; negative refuses independent reproducibility even if checksum identical, no recanonicalization to invent second proof.
- **Reviewer evidence:** NotRun; reviewer retains input identity and separate worker lineage/run records with actual materialization steps, plus both compared output digests.

## CASE-REL-012

[Controlling requirement REL-012](RELEASE.md#rel-012). **NotRun.**

- **Paired fixture:** Release gate fixture has executed positive and negative evidence for selected synthetic D1C scope; negative replaces required executed durability case with Skip while leaving all others passed.
- **Expected observations:** Control may count exact executed gates for that scope only; negative remains blocked, with Skip visible and no promotion of G1-V/AP1 or other scope as substitute.
- **Reviewer evidence:** NotRun; reviewer keeps mandatory gate matrix, expected status and target-specific evidence, no real test or qualified release inferred from worksheet.

## CASE-REL-013

[Controlling requirement REL-013](RELEASE.md#rel-013). **NotRun.**

- **Paired fixture:** Control joins DAG, safety, reproducibility and mandatory suite evidence all named for artifact A/profile Q; negative supplies identical-looking suite pass bound to artifact B only.
- **Expected observations:** Control can evaluate eligibility from matched evidence; negative reports unmatched gate, leaving prior release unchanged and not counting B evidence for A.
- **Reviewer evidence:** NotRun; reviewer retains independent keyed join table, candidate and evidence digest/scope, and no promotion or alias mutation.

## CASE-REL-014

[Controlling requirement REL-014](RELEASE.md#rel-014). **NotRun.**

- **Paired fixture:** Control SBOM covers actual resolved target closure and each bundled asset; negative removes one packaged test-fixture font from the inventory despite unchanged packaged bytes and manifest dependencies.
- **Expected observations:** Control qualifies inventory review if required rights/safety evidence matches; negative blocks eligibility on missing actual bundled asset and cannot rely on manifest-only SBOM.
- **Reviewer evidence:** NotRun; reviewer ties independent package member list and dependency closure to SBOM, sanitized rights proof references and no artifact approval.

## CASE-REL-015

[Controlling requirement REL-015](RELEASE.md#rel-015). **NotRun.**

- **Paired fixture:** Mock authorized issuer creates scoped attestation for immutable control subject A and its exact source/profile; negative changes attestation subject to B while signatures remain valid for B.
- **Expected observations:** Control subject-specific issuance can stand as attestation, not approval to publish; negative cannot attest or elevate A using a valid but wrong-subject record.
- **Reviewer evidence:** NotRun; reviewer keeps input policy map, signature/subject fixtures and exact mismatch trace, no real credentials or signing invocation.

## CASE-REL-016

[Controlling requirement REL-016](RELEASE.md#rel-016). **NotRun.**

- **Paired fixture:** Control independent verifier pins permitted issuer K for intended subject/source/audience; negative substitutes revoked issuer K with otherwise valid signed record and same bytes/digest.
- **Expected observations:** Control may confirm verified scoped provenance; negative blocks handoff despite matching bytes, using pinned policy rather than trust suggested by artifact.
- **Reviewer evidence:** NotRun; reviewer retains frozen trust snapshots and exact verified/revoked causes, while evidence review and previous published artifacts remain unchanged.

## CASE-REL-017

[Controlling requirement REL-017](RELEASE.md#rel-017). **NotRun.**

- **Paired fixture:** Control packet contains allowed digests and redacted diagnostics only; negative adds a synthetic secret marker into a diagnostic field using no real secret.
- **Expected observations:** Control can stage sanitized packet; negative blocks publication and reports leak category without revealing marker or quietly omitting required proof classification.
- **Reviewer evidence:** NotRun; reviewer checks marker never appears in release outputs, sanitized finding/policy trace and zero publication/approval side effects.

## CASE-REL-018

[Controlling requirement REL-018](RELEASE.md#rel-018). **NotRun.**

- **Paired fixture:** For candidate A, stage through built, verified, eligible, owner-approved and proved published in control; negative omits only owner publication approval yet requests transition to published.
- **Expected observations:** Control accepts distinct authorized state sequence; negative remains eligible at most, not approved or published even with authentic evidence packet.
- **Reviewer evidence:** NotRun; reviewer retains independent exact transition ledger, owner proof and no target effects or unintended repeated promotion.

## CASE-REL-019

[Controlling requirement REL-019](RELEASE.md#rel-019). **NotRun.**

- **Paired fixture:** Control approved audience is private team P for digest A/channel C/label V; negative changes only audience to public at planned handoff.
- **Expected observations:** Control has scoped publication intent only; negative refuses without staging rewrite, wider sharing or treating generic repo access as owner approval.
- **Reviewer evidence:** NotRun; reviewer compares approved tuple and attempted tuple against exact expected audience, with zero publication/visibility or deployment changes.

## CASE-REL-020

[Controlling requirement REL-020](RELEASE.md#rel-020). **NotRun.**

- **Paired fixture:** Mock destination C/V is confirmed fresh in control, with approved digest and scope; negative pre-seeds an unrelated object at same label before final requalification.
- **Expected observations:** Control may record verified no-overwrite published artifact only after positive mock identity readback; negative refuses and preserves unrelated bytes/audience unchanged.
- **Reviewer evidence:** NotRun; reviewer keeps required destination compare and before/after mock byte identities, with exactly zero overwrite attempts.

## CASE-REL-021

[Controlling requirement REL-021](RELEASE.md#rel-021). **NotRun.**

- **Paired fixture:** Mock publication response lost in both variants; independent authorized readback for control proves original A and same exact audience, negative returns wrong object digest at original label.
- **Expected observations:** Control reconciles original as known published without resending; negative stays unresolved/mismatch, no deletion, replacement or newer repackage, and no claim definitively unpublished.
- **Reviewer evidence:** NotRun; reviewer records stable attempt, approved/observed tuples and zero unauthorized effects, not receipt from matching name alone.

## CASE-REL-022

[Controlling requirement REL-022](RELEASE.md#rel-022). **NotRun.**

- **Paired fixture:** Control verified publication packet contains immutable digest/profile/evidence and routed to authorized handoff-only consumer; negative consumer requests automatic rollout based on same packet alone.
- **Expected observations:** Control returns deploy-disabled handoff metadata, not action; negative rollout request refuses without independent downstream approval and verified conditions. Published state remains unchanged.
- **Reviewer evidence:** NotRun; reviewer inspects expected packet fields plus zero deployment/target calls or credential handoff in both variants.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L97: literal candidate | Review context |
| Scope | L25: literal candidate | Review context |
| Ownership | L41: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L58: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L25: literal candidate | Review context |
| Data model | L10: literal candidate | Review context |
| Interfaces | L19: literal candidate | Review context |
| Behaviour | L17: literal candidate | Review context |
| Algorithms | L163: literal candidate | Review context |
| State management | L11: literal candidate | Review context |
| Integration | L59: literal candidate | Review context |
| Concurrency | L41: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L73: literal candidate | Review context |
| Resource safety | L17: literal candidate | Review context |
| Security | L41: literal candidate | Review context |
| Privacy | L51: literal candidate | Review context |
| Errors | L67: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L17: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L25: literal candidate | Review context |
| Extensibility | L25: literal candidate | Review context |
| Configuration | L25: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Interoperability | L51: literal candidate | Review context |
| Compliance | L123: literal candidate | Review context |
| Testing | L1: Release packaging and publication acceptance cases | Review section |
| Implementation plan | L11: literal candidate | Review context |
| Acceptance criteria | L1: Release packaging and publication acceptance cases | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
