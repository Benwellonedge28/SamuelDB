---
document_id: "SDB-DOC-AB8F8EDB2E7133D4115E"
title: "Release packaging, publishing and custody evidence invalidation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/RELEASE-REQUALIFY"
contract_level: 1
design_path: "docs/ci-cd/RELEASE-REQUALIFY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P100"]
prior_document_sha256: "94f1c05f4104cb3dbba52bd88e49f3200e455d13e85d9db614939a8c34cbf302"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "59df3ab580c9ca394d9bdab596eab4920ca96a93eaaa2933b442833e255aa6e1"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Release packaging, publishing and custody evidence invalidation

**Revision 139 · design only · NotRun.** These reopening requirements augment the existing controls, cases and logical job boundaries. See the [evidence invalidation policy](INVALIDATION.md) before applying a narrower requalification.

## REQUALIFY-REL-001

[Control REL-001](RELEASE.md#rel-001) · [Acceptance case](RELEASE-CASES.md#case-rel-001) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-001). **NotRun.**

- **Change or observation loss:** Design package or experiment is later requested as qualified product or runtime evidence
- **Stale proof and retained evidence:** The earlier outcome remains true only for its original kind and exact subject; retain immutable ZIP/build proof and NotRun worksheets without reclassifying them as executable or published evidence.
- **Minimum reopening evidence:** Require explicit product request and independently qualified target/runtime evidence, provenance and owner approval under new classification. Old design/experiment cannot proceed to product publication or deployment.

## REQUALIFY-REL-002

[Control REL-002](RELEASE.md#rel-002) · [Acceptance case](RELEASE-CASES.md#case-rel-002) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-002). **NotRun.**

- **Change or observation loss:** Branch alias advances or staged content/baseline blob differs after approved source freeze
- **Stale proof and retained evidence:** Original plan and receipts remain historical for pinned source tuple only. Retain expected and observed commit, tree, baseline and inventory identities; quarantine any candidate made from mixed inputs.
- **Minimum reopening evidence:** Resolve and approve exact new source tuple before rebuilding/repackaging and independent comparison; downstream consumers cannot select a newer artifact by alias under old scope.

## REQUALIFY-REL-003

[Control REL-003](RELEASE.md#rel-003) · [Acceptance case](RELEASE-CASES.md#case-rel-003) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-003). **NotRun.**

- **Change or observation loss:** Effective resolved target feature set, provider role or applicable release policy changes
- **Stale proof and retained evidence:** Old allowlist and passing cases describe only prior target/context; retain previous resolved closure/diffs and do not mark later unqualified optional profile eligible.
- **Minimum reopening evidence:** Recompute and review allowed tuple and effective features, explicitly opt in where permitted, and execute currently required profile-specific evidence. No package promotion or automatic alternate target.

## REQUALIFY-REL-004

[Control REL-004](RELEASE.md#rel-004) · [Acceptance case](RELEASE-CASES.md#case-rel-004) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-004). **NotRun.**

- **Change or observation loss:** Build transitive closure adds unsafe/FFI, generated path, new build script, native link or unreviewed evidence
- **Stale proof and retained evidence:** Challenge exact target's earlier P-SAFE finding if actual resolved closure differs; retain old closure graph, lock and refused linker/code evidence without exposing source secrets.
- **Minimum reopening evidence:** Independent owner review actual new source/dependency/generated/build closure and reproduce target with qualified policy. Block countable builds/releases while unknown; cannot waive with source-only lint.

## REQUALIFY-REL-005

[Control REL-005](RELEASE.md#rel-005) · [Acceptance case](RELEASE-CASES.md#case-rel-005) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-005). **NotRun.**

- **Change or observation loss:** Reviewed lock, compiler/action pin, builder image, provenance settings or target flags no longer match proposed run
- **Stale proof and retained evidence:** Original artifact identity and matches remain historical; prior toolchain approval and reproducibility do not transfer. Preserve expected-versus-observed digests and safe flags, without executing unresolved pin inputs.
- **Minimum reopening evidence:** Review new pins, create exact new build tuple and regenerate closure/suite/rebuild evidence for affected target; block old label reuse or audit claims of same build.

## REQUALIFY-REL-006

[Control REL-006](RELEASE.md#rel-006) · [Acceptance case](RELEASE-CASES.md#case-rel-006) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-006). **NotRun.**

- **Change or observation loss:** Untrusted job accidentally gains publisher/signing access or isolation evidence is lost for an actual result
- **Stale proof and retained evidence:** Result produced under suspect execution loses release eligibility even if compile output is correct. Preserve redacted privilege/effect trace and inventory of potentially affected objects; no forwarding bytes or credentials to publication.
- **Minimum reopening evidence:** Resolve any possible credential or publication effect through owning security authority before retry, then rerun only in newly verified isolated context. No new release use of untrusted outputs.

## REQUALIFY-REL-007

[Control REL-007](RELEASE.md#rel-007) · [Acceptance case](RELEASE-CASES.md#case-rel-007) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-007). **NotRun.**

- **Change or observation loss:** Candidate upload loses lease completion, exact member presence cannot be verified or namespace is reused
- **Stale proof and retained evidence:** A readable part of stage is not final immutable artifact evidence. Preserve original private candidate tuple, known members and unresolved upload/publication distinction; avoid replacing actual observed content by latest label.
- **Minimum reopening evidence:** Reverify exact staged identity/inventory and ownership from original attempt; if it was provably abandoned, allocate separately approved new private stage. Block incomplete stage acceptance and external visibility.

## REQUALIFY-REL-008

[Control REL-008](RELEASE.md#rel-008) · [Acceptance case](RELEASE-CASES.md#case-rel-008) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-008). **NotRun.**

- **Change or observation loss:** Observed member alias, added member, truncated input, unexpected type or digest mismatch appears against expected complete artifact
- **Stale proof and retained evidence:** Previously checked matching members remain observations, not a complete artifact verdict. Preserve expected/actual inventories and isolate changed bytes read-only; never imply damaged bundle was verified or rewrite under prior digest.
- **Minimum reopening evidence:** Require wholly verified frozen valid membership and resulting artifact digest under intended policy; if owner approves corrected product, create different candidate as necessary. No release from partial verification.

## REQUALIFY-REL-009

[Control REL-009](RELEASE.md#rel-009) · [Acceptance case](RELEASE-CASES.md#case-rel-009) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-009). **NotRun.**

- **Change or observation loss:** Design ZIP compressor/metadata configuration changes while member content remains equal
- **Stale proof and retained evidence:** Old exact byte reproducibility and package digest no longer cover regenerated bytes. Retain both hashes and normalized member comparison; historical P100 evidence is unchanged, never auto-closed by inventory parity.
- **Minimum reopening evidence:** Rebuild independently against same pinned canonical toolchain for exact prior claim, or record separately approved new package and its narrower reproducibility evidence. Do not reuse old ZIP identity.

## REQUALIFY-REL-010

[Control REL-010](RELEASE.md#rel-010) · [Acceptance case](RELEASE-CASES.md#case-rel-010) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-010). **NotRun.**

- **Change or observation loss:** Product package option, compressed metadata or bundled asset changes, even if executables unchanged
- **Stale proof and retained evidence:** Original product package attestations and publish intent bind previous exact archive bytes. Retain old archive/member digests and new diff; do not mislabel new package as older release.
- **Minimum reopening evidence:** Requalify product build/package inputs and expected full artifact digest, required reproducibility and attestation, then acquire current exact publish intent. Block replacement at old label.

## REQUALIFY-REL-011

[Control REL-011](RELEASE.md#rel-011) · [Acceptance case](RELEASE-CASES.md#case-rel-011) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-011). **NotRun.**

- **Change or observation loss:** Independent rebuild actually reused original output/cache evidence or verifier lineage is missing
- **Stale proof and retained evidence:** Exact checksum comparison may still show bytes equal but no longer independent reproduction. Retain both lineage facts and the non-independent observation as limited evidence, not pass.
- **Minimum reopening evidence:** Repeat under separate clean qualified builder with frozen inputs and independently materialized artifacts, then compare bytes. Hold release claims dependent on reproducibility until verified.

## REQUALIFY-REL-012

[Control REL-012](RELEASE.md#rel-012) · [Acceptance case](RELEASE-CASES.md#case-rel-012) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-012). **NotRun.**

- **Change or observation loss:** Mandatory test evidence becomes Skip/NotRun, fixture superseded, hardware/provider/profile changed or old runner trace unavailable
- **Stale proof and retained evidence:** Prior pass stays historical with its original fixture/target. Do not classify disabled conditional row as current pass or treat G1-V/AP1/D1C evidence as broader runtime support.
- **Minimum reopening evidence:** Restore exact executable scope and rerun affected mandatory tests with independent expected outcomes and review for current target. Block product release until all required phases have countable proof.

## REQUALIFY-REL-013

[Control REL-013](RELEASE.md#rel-013) · [Acceptance case](RELEASE-CASES.md#case-rel-013) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-013). **NotRun.**

- **Change or observation loss:** One member of release evidence join references wrong target/artifact, is detached or no longer verifiable
- **Stale proof and retained evidence:** Eligibility for affected exact claim is invalid; retain matched unaffected evidence separately and trace missing/conflicting joins. Existing other release identities are not overwritten.
- **Minimum reopening evidence:** Obtain missing exact fresh owner evidence and rerun immutable tuple join; propagate any changed digest back to affected checks. No publishing on partial eligibility or borrowed passes.

## REQUALIFY-REL-014

[Control REL-014](RELEASE.md#rel-014) · [Acceptance case](RELEASE-CASES.md#case-rel-014) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-014). **NotRun.**

- **Change or observation loss:** SBOM no longer matches effective closure, a new bundled asset appears or rights review is withdrawn
- **Stale proof and retained evidence:** Original inventory/rights evidence covers earlier verified dependencies/bytes only. Preserve dependency/asset difference and scoped missing rights evidence, not confidential raw files.
- **Minimum reopening evidence:** Recompute exact effective built and bundled inventory, obtain independent review for changed obligations, and rebind to candidate digest. Block product publication until complete.

## REQUALIFY-REL-015

[Control REL-015](RELEASE.md#rel-015) · [Acceptance case](RELEASE-CASES.md#case-rel-015) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-015). **NotRun.**

- **Change or observation loss:** Attestation subject, issuer authorization, build identity or policy scope no longer matches intended artifact
- **Stale proof and retained evidence:** Existing signature remains historical for its actual subject/issuer; cannot elevate changed artifact/kind or authorize publish. Preserve old envelope and mismatch summary while keeping signing material private.
- **Minimum reopening evidence:** Reverify exact eligible immutable subject and current issuer/policy before any new issuance, with separate independent verification and publication intent. No signing on unknown prior side-effects.

## REQUALIFY-REL-016

[Control REL-016](RELEASE.md#rel-016) · [Acceptance case](RELEASE-CASES.md#case-rel-016) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-016). **NotRun.**

- **Change or observation loss:** Pinned independent verifier trust is revoked, expected source/audience differs or attestation proof not available
- **Stale proof and retained evidence:** Valid-looking signature or byte match is insufficient; provenance verdict suspended for affected target. Preserve the old trust snapshot and scoped revoked/unverified trace; don't use artifact-supplied trust.
- **Minimum reopening evidence:** Require approved current trust, independently verified exact subject/chain and matching expected audience/source/target. Block handoff, not quietly replacing previously distributed bytes or approval.

## REQUALIFY-REL-017

[Control REL-017](RELEASE.md#rel-017) · [Acceptance case](RELEASE-CASES.md#case-rel-017) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-017). **NotRun.**

- **Change or observation loss:** Evidence packet contains new unreviewed fields, synthetic secret signal or demonstrable credential/dataset material
- **Stale proof and retained evidence:** Packet becomes restricted incident evidence, not publishable artifact. Retain only approved protected forensic evidence and redacted explanation; removal cannot quietly change status or eviscerate required proof.
- **Minimum reopening evidence:** Owner triages possible exposure/effects first; reconstruct authorized minimum evidence packet, revalidate complete proof and bind its exact new digest. Block publication while leak or missing evidence unresolved.

## REQUALIFY-REL-018

[Control REL-018](RELEASE.md#rel-018) · [Acceptance case](RELEASE-CASES.md#case-rel-018) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-018). **NotRun.**

- **Change or observation loss:** Ledger transitions lack owner proof, a verified identity changes mid-chain or publication result is ambiguous
- **Stale proof and retained evidence:** Keep last proved state exact, store pending observation separately, and never turn eligibility/approval into published flag on uncertain delivery. Preserve original attempt references rather than duplicate rows or label reuse.
- **Minimum reopening evidence:** Obtain exact matching authority for next legal state or resolve original publication first; re-evaluate eligibility if identity/policy changed. Block stronger state and downstream deploy handoff.

## REQUALIFY-REL-019

[Control REL-019](RELEASE.md#rel-019) · [Acceptance case](RELEASE-CASES.md#case-rel-019) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-019). **NotRun.**

- **Change or observation loss:** Approved digest, channel controller, label, audience or evidence scope differs at actual publication request
- **Stale proof and retained evidence:** Original intent remains scoped to approved tuple and cannot grant changed disclosure. Preserve requested/approved difference privately; no effect under old grant, and prior published artifacts remain untouched.
- **Minimum reopening evidence:** Reconfirm explicit current authorization for exact revised tuple, with matched eligibility/provenance. If prior publish uncertain, resolve before accepting revised intent; block wider visibility and deployment.

## REQUALIFY-REL-020

[Control REL-020](RELEASE.md#rel-020) · [Acceptance case](RELEASE-CASES.md#case-rel-020) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-020). **NotRun.**

- **Change or observation loss:** Destination label becomes occupied, namespace authority changes or matched remote bytes cannot be verified after submission
- **Stale proof and retained evidence:** Fresh no-overwrite permission no longer sufficient; preserve existing occupant and original attempted publish facts. Known pre-write mismatch refuses; possible accepted write is uncertain rather than no-effect.
- **Minimum reopening evidence:** Requalify exact channel, current freshness/no-overwrite and expected digest; resolve original first if possible effect, or obtain separately approved fresh label. No repair by overwrite/delete/relabel.

## REQUALIFY-REL-021

[Control REL-021](RELEASE.md#rel-021) · [Acceptance case](RELEASE-CASES.md#case-rel-021) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-021). **NotRun.**

- **Change or observation loss:** Release result is partial, acknowledgement is lost or authorized readback shows unrelated bytes
- **Stale proof and retained evidence:** Publication remains original unresolved or matched-partial; keep exact attempted digest, destination and approved audience, without declaring unpublished or cleanup of unknown remote object.
- **Minimum reopening evidence:** Use independently authorized readback to reconcile exact existing artifact/audience and send only still-missing permitted components after accounted decision. Block recapture/fresh publish and downstream confirmation until known.

## REQUALIFY-REL-022

[Control REL-022](RELEASE.md#rel-022) · [Acceptance case](RELEASE-CASES.md#case-rel-022) · [Job handoff](RELEASE-HANDOFFS.md#handoff-rel-022). **NotRun.**

- **Change or observation loss:** Publication becomes uncertain/disputed, proof is revoked or deployment target/audience differs from release packet
- **Stale proof and retained evidence:** Handoff packet is historical scoped evidence at best, not current change authority; record blockage and preserve exact old digest and current proof gap. Do not alter deployment state automatically.
- **Minimum reopening evidence:** Resolve exact publication and requalify intended packet/provenance/profile/audience, then require separate current deployment approval and release controls. No rollout or credential handoff based on prior packet alone.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Scope | L9: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L27: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L66: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L26: literal candidate | Review context |
| Data model | L65: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L91: literal candidate | Review context |
| State management | L58: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L34: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L75: literal candidate | Review context |
| Resource safety | L41: literal candidate | Review context |
| Security | L19: literal candidate | Review context |
| Privacy | L137: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L51: literal candidate | Review context |
| Recovery | L51: literal candidate | Review context |
| Persistence | L18: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L26: literal candidate | Review context |
| Extensibility | L25: literal candidate | Review context |
| Configuration | L25: literal candidate | Review context |
| Observability | L1: Release packaging, publishing and custody evidence invalidation | Review section |
| Interoperability | L59: literal candidate | Review context |
| Compliance | L25: literal candidate | Review context |
| Testing | L1: Release packaging, publishing and custody evidence invalidation | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L1: Release packaging, publishing and custody evidence invalidation | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | L171: literal candidate | Review context |
| Risks | L33: literal candidate | Review context |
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
