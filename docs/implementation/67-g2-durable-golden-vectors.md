---
document_id: "SDB-DOC-544065DE069442A9E2E0"
title: "D1 golden byte vectors and independent checks"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/67-g2-durable-golden-vectors"
contract_level: 3
design_path: "docs/implementation/67-g2-durable-golden-vectors.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-544065DE069442A9E2E0-R159-01","REQ-544065DE069442A9E2E0-R159-02","REQ-544065DE069442A9E2E0-R160-01","REQ-544065DE069442A9E2E0-R160-02"]
test_ids: ["TEST-544065DE069442A9E2E0-R159-01","TEST-544065DE069442A9E2E0-R159-02","TEST-544065DE069442A9E2E0-R160-01","TEST-544065DE069442A9E2E0-R160-02"]
referenced_requirement_ids: []
prior_document_sha256: "fc24d73be655e2198faefaf810cb9eef01e66ed6dc01caf95f9a970ef4728f8c"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b8195e02a194fcb666aea11a8af5ba2137a724f72bacf535dac121d605141485"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-544065DE069442A9E2E0-R159-01","test":"TEST-544065DE069442A9E2E0-R159-01","status":"NotRun"},{"requirement":"REQ-544065DE069442A9E2E0-R159-02","test":"TEST-544065DE069442A9E2E0-R159-02","status":"NotRun"},{"requirement":"REQ-544065DE069442A9E2E0-R160-01","test":"TEST-544065DE069442A9E2E0-R160-01","status":"NotRun"},{"requirement":"REQ-544065DE069442A9E2E0-R160-02","test":"TEST-544065DE069442A9E2E0-R160-02","status":"NotRun"}]
---

# D1 golden byte vectors and independent checks

**Design fixtures only.** Hex in this document is inert synthetic test data; no file, credential, production record, or executable end-to-end test is included. Writers/decoders can use these examples to cross-check a future Safe Rust implementation. Format source: [bootstrap](64-store-bootstrap-and-authority-slots.md), [WAL](65-wal-payload-and-chain-encoding.md), [manifests](66-manifest-and-checkpoint-payloads.md). The authority CRC and byte SHA assertions were checked using independent CRC32C formulations; this is not a qualified filesystem test.

## Fixture context

Store ID is 01..10 hex; writer 10..1f, provider ID all 20, Tx IDs all 30 and all 31, tenant all 40, client all 50, logical object all 60. Values are synthetic: key text a, typed decimal 12.3 canonical bytes 04 08 03 02 01 7b 03 02 02 01; any display scale 2 belongs to its descriptor, not these bytes. Key A and B are single bytes in their respective CV1 bytes values; physical WAL objects seven and eight; commits valid position 1 and an abort with no new commit. Catalog and policy epochs are 1 in this synthetic empty-baseline exercise; compare structural validity only, not an executable relational catalog. Request preimages are canonical maps of operation=put, tenant=fixture tenant, typed arguments (key a, logical object, value decimal 12.3 for A or integer zero for B), schema=1 and effect_scope (policy_epoch=1, profile=fixture-rel). The retry/caller keys differ; they do not become type or value semantics. The sample genesis manifest points to an active WAL7 descriptor; after the first verified checkpoint, generation 1 has one known commit, two outcomes (one abort), a sealed chain of WAL7→8, and describes empty new WAL10 as the required active object. Create/sync an exact matching header for WAL10 before treating the described fixture as publishable. This does not contain catalog/row data segments; not a standalone restorable database image. An attempt to qualify generation 1 as a ready database using only these bytes must refuse.

## Byte lengths and independent whole-fixture SHA-256

| Fixture | Bytes | Raw SHA-256 of fixture bytes (not domain digest) |
|---|---:|---|
| Store.meta | 68 | c7c20de452f7f436de192e596bc1ae890392d355a0dd3f9db764a0525867af63 |
| Request A canonical CV1 preimage | 177 | 2eaf0e9c89d21e45d986fde9859a9756328420e04cd5d694d93246db22066519 |
| Request B canonical CV1 preimage | 170 | 46cfc8069e361d79ec7388fef7e582adbda9750245ca97b4f90bbff2011dd916 |
| WAL object 7 header | 64 | 31bdf6282579f4513610c1ca13f253951461211d4d7ff105b37a0d92ee77a3f9 |
| TxBegin frame ordinal 0 | 149 | 0810ed5fb374253913f3f00b02119b8b102b1ff6576efe93e38d3d043efa434c |
| Mutation frame ordinal 1 | 76 | f60fa1673a546ff90689fb93ac34786183b664fa7021da133e83e956c0993740 |
| Intent frame ordinal 2 | 57 | c27903e95237059214777481c6e5333bdcaa4a15dab58947fa6d98391ae8f72a |
| Commit frame ordinal 3 | 128 | cd06686c4790de48026a17b27b918e1da3e6e0da42910dabf27f832ac1fa51dc |
| End of WAL 7 ordinal 4 | 100 | 7cefc85194526204d4fe674f31b0c6605ad487be9e77752196c52eaa363c18ca |
| Full sealed WAL 7 | 574 | f02871dfddbfe0449f291375b2a6aa894114e32cce8cab305e740c17f289c85a |
| Full abort-only sealed WAL 8 | 291 | 63e7b710c7aec42d178eb2f009e3e34c818a8a10f524ccd84b40f9a7937fb09b |
| Genesis manifest file | 237 | e24a2a057d143cb9dd2616a5566e66c4686e24893a1531f3b08387323cc25b25 |
| Genesis CURRENT.A | 100 | 0f45f098de830f8d50ebabacf00a525cc4fbaa9b3c7b74fb257584ea4d88dd8e |
| Outcome checkpoint object 9 | 471 | d906a91a43ccd27c0109555beacb0ce81c68d86e4dac1545706cd156d952cb77 |
| Generation 1 manifest file | 687 | fe928559ee948d8379384826cd00b01fb45d48df37ba3ba5a7148726c70d9054 |
| Generation 1 CURRENT.B | 100 | bcd3c9fbcfb5b08741d1ba57b95cc81de579a00b34f85d3da2ea8223dc100658 |

## Domain-qualified hashes

| Value | Expected hex |
|---|---|
| RequestDigest A | f96314ad9f4860a53c9e60b5f91396145b22bdf2796d0c19ce694860b5eb5b7e |
| RequestDigest B | 070735a5a353a9a9ea08f209925d19069003e4c4522cfa3645832e62bce932e5 |
| Commit batch digest | 1aa1e4e4a6114f45ea62f9aa09b4e0cc7441a68585173a5421cfe2c0b43b373c |
| WAL7 prefix before End | c2dc6e2a8a9a4cb677ec79a84a07f52302cd0ea8900933b13a22095946be1f3d |
| Full sealed WAL7 domain digest | c135e59536aa9b1acf1f8ce9538c20f6b1257001806f2a6e4a78f2e6ef91c653 |
| Full sealed WAL8 domain digest | c63b94f737e8ee84838174ca1cc0ac1d3c5bd7b3931ffdde8a7bca7034fdaa2b |
| Genesis Manifest payload digest | 3b96aafda5d7f9f5cecb64cbfc2f7d55257dd03ec537cbcb273bde042a7d994b |
| Outcome checkpoint full object digest | 67d92c49e836a6b0e8ea2e990602d9fd114be38efc78811d9e6ee241c593adf7 |
| Generation 1 Manifest payload digest | 9d9f9f581796c6bad250bbb2b264dce5775deddb894f52b956aa3cb167e039af |

## Exact hex: representative complete frames and metadata

Whitespace here is presentation only. The table SHA for a row uses raw bytes of exactly that row. Full sealed WAL7 is the header and its five verified frames concatenated. Test-specific hex can be reconstructed from docs; preserve sequence/terminal proof and compare the hashes above.

### Store.meta

```text
53 44 42 4d 45 54 41 31 01 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
20 20 20 20 20 20 20 20 20 20 20 20 20 20 20 20
07 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00
c4 d0 fe bd
```

### Request A canonical CV1 preimage

```text
09 ae 01 06 09 61 72 67 75 6d 65 6e 74 73 09 33
06 03 6b 65 79 06 01 61 06 06 6f 62 6a 65 63 74
07 10 60 60 60 60 60 60 60 60 60 60 60 60 60 60
60 60 06 05 76 61 6c 75 65 04 08 03 02 01 7b 03
02 02 01 06 0c 65 66 66 65 63 74 5f 73 63 6f 70
65 09 28 06 0c 70 6f 6c 69 63 79 5f 65 70 6f 63
68 03 02 01 01 06 07 70 72 6f 66 69 6c 65 06 0b
66 69 78 74 75 72 65 2d 72 65 6c 06 09 6f 70 65
72 61 74 69 6f 6e 06 03 70 75 74 06 06 73 63 68
65 6d 61 03 02 01 01 06 06 74 65 6e 61 6e 74 07
10 40 40 40 40 40 40 40 40 40 40 40 40 40 40 40
40
```

### WAL object 7 header

```text
53 44 42 57 41 4c 30 31 01 00 00 00 40 00 00 00
02 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
07 00 00 00 00 00 00 00 36 7e c4 0f 00 00 00 00
```

### TxBegin frame ordinal 0

```text
10 00 00 00 81 00 00 00 00 00 00 00 00 00 00 00
30 30 30 30 30 30 30 30 30 30 30 30 30 30 30 30
00 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00
01 00 00 00 00 00 00 00 07 00 00 00 00 00 00 00
f9 63 14 ad 9f 48 60 a5 3c 9e 60 b5 f9 13 96 14
5b 22 bd f2 79 6d 0c 19 ce 69 48 60 b5 eb 5b 7e
01 40 40 40 40 40 40 40 40 40 40 40 40 40 40 40
40 05 00 00 00 06 03 70 75 74 50 50 50 50 50 50
50 50 50 50 50 50 50 50 50 50 03 00 00 00 07 01
41 79 5b 3c e3
```

### Mutation frame ordinal 1

```text
11 00 00 00 38 00 00 00 01 00 00 00 00 00 00 00
30 30 30 30 30 30 30 30 30 30 30 30 30 30 30 30
60 60 60 60 60 60 60 60 60 60 60 60 60 60 60 60
01 03 00 00 00 06 01 61 00 01 0a 00 00 00 04 08
03 02 01 7b 03 02 02 01 be 3b aa ee
```

### Commit frame ordinal 3

```text
13 00 00 00 6c 00 00 00 03 00 00 00 00 00 00 00
30 30 30 30 30 30 30 30 30 30 30 30 30 30 30 30
01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
02 00 00 00 00 00 00 00 03 00 00 00 f9 63 14 ad
9f 48 60 a5 3c 9e 60 b5 f9 13 96 14 5b 22 bd f2
79 6d 0c 19 ce 69 48 60 b5 eb 5b 7e 1a a1 e4 e4
a6 11 4f 45 ea 62 f9 aa 09 b4 e0 cc 74 41 a6 85
85 17 3a 54 21 cf e2 c0 b4 3b 37 3c c4 e4 3a 59
```

### Full abort-only sealed WAL 8

```text
53 44 42 57 41 4c 30 31 01 00 00 00 40 00 00 00
02 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
08 00 00 00 00 00 00 00 09 9d dd 53 00 00 00 00
15 00 00 00 6b 00 00 00 00 00 00 00 00 00 00 00
31 31 31 31 31 31 31 31 31 31 31 31 31 31 31 31
40 40 40 40 40 40 40 40 40 40 40 40 40 40 40 40
08 00 00 00 00 00 00 00 05 00 00 00 06 03 70 75
74 50 50 50 50 50 50 50 50 50 50 50 50 50 50 50
50 03 00 00 00 07 01 42 07 07 35 a5 a3 53 a9 a9
ea 08 f2 09 92 5d 19 06 90 03 e4 c4 52 2c fa 36
45 83 2e 62 bc e9 32 e5 01 00 00 1a eb 5c 6d 14
00 00 00 50 00 00 00 01 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 c1
35 e5 95 36 aa 9b 1a cf 1f 8c e9 53 8c 20 f6 b1
25 70 01 80 6f 2a 6e 4a 78 f2 e6 ef 91 c6 53 01
bc bb 49 31 51 1c d0 32 db 61 25 ce 25 90 28 74
ac 8c 5f 12 e0 91 0c 43 57 b1 b3 23 af 97 16 5e
37 3d a8
```

### Genesis CURRENT.A

```text
53 44 42 43 55 52 30 31 01 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
00 00 00 00 00 00 00 00 10 11 12 13 14 15 16 17
18 19 1a 1b 1c 1d 1e 1f 01 00 00 00 00 00 00 00
3b 96 aa fd a5 d7 f9 f5 ce cb 64 cb fc 2f 7d 55
25 7d d0 3e c5 37 cb cb 27 3b de 04 2a 7d 99 4b
5a 33 a2 ad
```

### Outcome checkpoint object 9

```text
53 44 42 4f 55 54 30 31 01 00 00 00 40 00 00 00
04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
09 00 00 00 00 00 00 00 dd cb 3f 7a 00 00 00 00
06 00 00 00 40 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
01 00 00 00 00 00 00 00 10 11 12 13 14 15 16 17
18 19 1a 1b 1c 1d 1e 1f 08 00 00 00 00 00 00 00
01 00 00 00 00 00 00 00 02 00 00 00 00 00 00 00
09 f1 6e 0f 04 00 00 00 91 00 00 00 01 00 00 00
00 00 00 00 40 40 40 40 40 40 40 40 40 40 40 40
40 40 40 40 05 00 00 00 06 03 70 75 74 50 50 50
50 50 50 50 50 50 50 50 50 50 50 50 50 03 00 00
00 07 01 41 07 00 00 00 00 00 00 00 f9 63 14 ad
9f 48 60 a5 3c 9e 60 b5 f9 13 96 14 5b 22 bd f2
79 6d 0c 19 ce 69 48 60 b5 eb 5b 7e 30 30 30 30
30 30 30 30 30 30 30 30 30 30 30 30 01 01 00 00
00 00 00 00 00 10 11 12 13 14 15 16 17 18 19 1a
1b 1c 1d 1e 1f 07 00 00 00 00 00 00 00 03 00 00
00 00 00 00 00 26 4f ae b4 04 00 00 00 8a 00 00
00 02 00 00 00 00 00 00 00 40 40 40 40 40 40 40
40 40 40 40 40 40 40 40 40 05 00 00 00 06 03 70
75 74 50 50 50 50 50 50 50 50 50 50 50 50 50 50
50 50 03 00 00 00 07 01 42 08 00 00 00 00 00 00
00 07 07 35 a5 a3 53 a9 a9 ea 08 f2 09 92 5d 19
06 90 03 e4 c4 52 2c fa 36 45 83 2e 62 bc e9 32
e5 31 31 31 31 31 31 31 31 31 31 31 31 31 31 31
31 02 01 10 11 12 13 14 15 16 17 18 19 1a 1b 1c
1d 1e 1f 08 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 9c d5 a5 71
```

### Generation 1 manifest file

```text
53 44 42 4d 41 4e 30 31 01 00 00 00 40 00 00 00
04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
02 00 00 00 00 00 00 00 f0 c4 0f 60 00 00 00 00
01 00 00 00 5b 02 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
01 00 00 00 00 00 00 00 3b 96 aa fd a5 d7 f9 f5
ce cb 64 cb fc 2f 7d 55 25 7d d0 3e c5 37 cb cb
27 3b de 04 2a 7d 99 4b 01 00 00 00 00 00 00 00
01 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00
01 10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e
1f 09 00 00 00 00 00 00 00 03 00 00 00 10 11 12
13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f 09 00 00
00 00 00 00 00 04 00 d7 01 00 00 00 00 00 00 67
d9 2c 49 e8 36 a6 b0 e8 ea 2e 99 06 02 d9 fd 11
4b e3 8e fc 78 81 1d 9e 6e e2 41 c5 93 ad f7 10
11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f 07
00 00 00 00 00 00 00 05 00 3e 02 00 00 00 00 00
00 c1 35 e5 95 36 aa 9b 1a cf 1f 8c e9 53 8c 20
f6 b1 25 70 01 80 6f 2a 6e 4a 78 f2 e6 ef 91 c6
53 10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e
1f 08 00 00 00 00 00 00 00 05 00 23 01 00 00 00
00 00 00 c6 3b 94 f7 37 e8 ee 84 83 81 74 ca 1c
c0 ac 1d 3c 5b d7 b3 93 1f fd de 8a 7b ca 70 34
fd aa 2b 02 00 00 00 10 11 12 13 14 15 16 17 18
19 1a 1b 1c 1d 1e 1f 07 00 00 00 00 00 00 00 05
00 3e 02 00 00 00 00 00 00 c1 35 e5 95 36 aa 9b
1a cf 1f 8c e9 53 8c 20 f6 b1 25 70 01 80 6f 2a
6e 4a 78 f2 e6 ef 91 c6 53 01 00 00 00 00 00 00
00 01 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 10 11 12 13 14 15 16
17 18 19 1a 1b 1c 1d 1e 1f 08 00 00 00 00 00 00
00 05 00 23 01 00 00 00 00 00 00 c6 3b 94 f7 37
e8 ee 84 83 81 74 ca 1c c0 ac 1d 3c 5b d7 b3 93
1f fd de 8a 7b ca 70 34 fd aa 2b 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 c1 35 e5 95 36
aa 9b 1a cf 1f 8c e9 53 8c 20 f6 b1 25 70 01 80
6f 2a 6e 4a 78 f2 e6 ef 91 c6 53 10 11 12 13 14
15 16 17 18 19 1a 1b 1c 1d 1e 1f 0a 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 c6 3b 94 f7 37
e8 ee 84 83 81 74 ca 1c c0 ac 1d 3c 5b d7 b3 93
1f fd de 8a 7b ca 70 34 fd aa 2b eb 7a b0 db
```

### Generation 1 CURRENT.B

```text
53 44 42 43 55 52 30 31 01 00 00 00 01 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
01 00 00 00 00 00 00 00 10 11 12 13 14 15 16 17
18 19 1a 1b 1c 1d 1e 1f 02 00 00 00 00 00 00 00
9d 9f 9f 58 17 96 c6 ba d2 50 bb b2 b2 64 dc e5
77 5d ed db 89 4f 52 b9 56 aa 3c b1 67 e0 39 af
68 d1 38 04
```

## Negative variants

1. Flip any bit in a WAL header identity without replacing its CRC. Expect invalid header. Replace CRC without matching authority context or batch digest: still not a valid substitute.
2. Truncate Commit by one CRC byte. An unsealed and genuinely uncommitted suffix may be incomplete, never applied; the same truncation in a required sealed region is corruption.
3. Substitute WAL8 with a byte-identical payload under different header/file identity: its expected full chain digest and object identity fail.
4. Use slot A bytes renamed CURRENT.B; exact slot/generation parity fails even if CRC matches.
5. Strip outcome-required bit 2 from a manifest referencing object 9. Typed semantic validation rejects the invalid profile, not merely checksum failure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L3: literal candidate | Review context |
| Does not own | L256: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L256: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L7: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L7: literal candidate | Review context |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L5: Fixture context | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L3: literal candidate | Review context |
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

Make the mode and evidence limits explicit at fixture consumption; no new fixture bytes are assigned.

### Complete the existing exact fixture set

The five previously hash-only entries have been independently reconstructed against their original published lengths, raw SHA-256 values and the registered CRC and domain digest rules. These are the original bytes, not assignments or new versions. The passive mode-1 audit intent kind 1 has a canonical CV1 Text payload audit (06 05 61 75 64 69 74); mode-2 D1C rejects an Intent in a candidate committed batch. Four missing component byte strings are below; full sealed WAL7 is the exact ordered concatenation of the original WAL7 header, TxBegin ordinal 0, Mutation ordinal 1, Intent ordinal 2 below, Commit ordinal 3, and End ordinal 4 below. No generation or checksum is inferred from this alone.

#### Request B canonical CV1 preimage

```text
09 a7 01 06 09 61 72 67 75 6d 65 6e 74 73 09 2c
06 03 6b 65 79 06 01 61 06 06 6f 62 6a 65 63 74
07 10 60 60 60 60 60 60 60 60 60 60 60 60 60 60
60 60 06 05 76 61 6c 75 65 03 01 00 06 0c 65 66
66 65 63 74 5f 73 63 6f 70 65 09 28 06 0c 70 6f
6c 69 63 79 5f 65 70 6f 63 68 03 02 01 01 06 07
70 72 6f 66 69 6c 65 06 0b 66 69 78 74 75 72 65
2d 72 65 6c 06 09 6f 70 65 72 61 74 69 6f 6e 06
03 70 75 74 06 06 73 63 68 65 6d 61 03 02 01 01
06 06 74 65 6e 61 6e 74 07 10 40 40 40 40 40 40
40 40 40 40 40 40 40 40 40 40
```

#### Genesis manifest file

```text
53 44 42 4d 41 4e 30 31 01 00 00 00 40 00 00 00
04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
01 00 00 00 00 00 00 00 03 a4 f7 73 00 00 00 00
01 00 00 00 99 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
01 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 10 11 12 13 14 15 16
17 18 19 1a 1b 1c 1d 1e 1f 07 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 51 b2 db 1e
```

#### Intent frame ordinal 2

```text
12 00 00 00 25 00 00 00 02 00 00 00 00 00 00 00
30 30 30 30 30 30 30 30 30 30 30 30 30 30 30 30
01 00 00 00 00 00 00 00 00 00 07 00 00 00 06 05
61 75 64 69 74 e8 70 52 d6
```

#### End of WAL 7 ordinal 4

```text
14 00 00 00 50 00 00 00 04 00 00 00 00 00 00 00
03 00 00 00 00 00 00 00 01 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
c2 dc 6e 2a 8a 9a 4c b6 77 ec 79 a8 4a 07 f5 23
02 cd 0e a8 90 09 33 b1 3a 22 09 59 46 be 1f 3d
33 0b 25 7d
```

Independent documentary result: all 16 raw byte lengths and SHA-256 values match the existing table; all 9 domain hash preimages match, including batch and sealed chain. Exact reconstructed frames carry the original CRC32C. This does not prove that a future engine emits, reads or persists these bytes.


Controlling design references: [63-g2-durable-format-profile.md](63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [74-d1c-semantic-vectors.md](74-d1c-semantic-vectors.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md).

**REQ-544065DE069442A9E2E0-R159-01.** The listed D1 golden table MUST remain mode 1 and byte-for-byte preserved. A D1C vector requires its own separately identified mode-2 semantic evidence; neither qualifies a provider.

**TEST-544065DE069442A9E2E0-R159-01 (NotRun; verifies REQ-544065DE069442A9E2E0-R159-01).** NotRun: feed a listed D1 fixture into a mode-2 semantic-vector runner. The runner rejects profile mismatch rather than recording a D1C pass.

**REQ-544065DE069442A9E2E0-R159-02.** MUST reproduce the original 16 mode-1 golden byte tuples, including the reconstructed passive audit Intent, genesis manifest and sealed WAL7 concatenation, without substituting a D1C typed operation or generating the sole test oracle with the production codec.

**TEST-544065DE069442A9E2E0-R159-02 (NotRun; verifies REQ-544065DE069442A9E2E0-R159-02).** NotRun: independently load all exact component bytes, compute raw and domain hashes, mutate a CRC-covered intent byte, and reject the changed frame; separately attempt that valid original Intent under mode 2 and reject the candidate batch.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Independent proposed field-level Mode3 cases are not new frozen whole-file vectors; the historic byte/hash tables remain untouched. For H=1 append exactly 24 bytes: 00000000000000000000000000000001 0000000000000000; H=3/count2 append 00000000000000000000000000000003 0200000000000000. No change to historic CRC/domain hash preimages.

### D1C-ID1 separate candidate exact reserve-only vector set

Synthetic candidate mode3 only. StoreID/TenantID 01..10 hex, WriterID 10..1f, provider bytes 20, TxID bytes 30, client bytes 50, key A, epoch 1; H=1 at clean genesis and first private proposal ObjectID2. The two FieldIDs are 1/2 in their own parent, policy epoch0, frontier0/catalog epoch0. The frozen create request uses exact D1C.1 logical representation, reserved catalog target1 and proposed descriptor; standalone reservation is WAL7 ordinal0 and End is ordinal1 (no commit), successor active WAL8 exact header is precreated and qualifies separately. The checkpoint OutcomeRoot covers verified WAL7 ordinal1, H2, allocation count1, outcome count0 and fence count0. Entry carries original WAL7 ordinal0. Manifest generation1 contains immutable Outcome object9 and sealed WAL7, plus active8; CURRENT.B matches exact payload. This is a reserve-only synthetic image: no descriptor published, no terminal receipt or engine/media qualification. A subsequent qualified distinct create proposes ID3; identical retry reports unknown without a new issue. No historic mode1/2 value or bytes changed.

| Candidate fixture | Bytes | Raw SHA-256 |
|---|---:|---|
| ID1-A Store.meta mode3 | 68 | e4d8abceacf7ac1938051c811a921cba57384682c2330cd433a87eea8b76a063 |
| ID1-B create descriptor | 106 | cc3654f1fa02fda633fed99a74dc764cf9fba421d59f6515262fd30316affbfc |
| ID1-C frozen create request | 213 | 07c69b75d4d6745d9dfe9ac4d8fe7d5dd8a5e0db28f2c2869b1aa5400a62f02a |
| ID1-D request digest | 32 | 99c85c8f3d4f7657e75d3e7246199859ef09ab5649e1f5c003282a88073b9a01 |
| ID1-E WAL7 header | 64 | 7a96854ccbc1ba17a349eed254a08037a9a4a3e7761b9a71eadfe7564b3e143e |
| ID1-F reservation ordinal0 | 163 | e5e5f91fd53c04f2e3b770b3650e57b9e803cadf0f8104eac13b9a98b2446c54 |
| ID1-G End ordinal1 | 100 | 655cbab08c8c8959a7d08aa23fb2691b85546d85ba31184dd8dc5fe32371444c |
| ID1-H full sealed WAL7 | 327 | f1b329ae881cab1b4e126eca36341c8d924d8342952a989b5e853106b0f62b9e |
| ID1-I active WAL8 header | 64 | d4c8edcc927d0cb8a81be282b3142aa9ca3c78bc204118898391a4d0d67031a5 |
| ID1-J genesis manifest | 237 | 215b024460d56eacce1cd490f169ddca0fe74ac4ec2204973be4a44f4d24c74e |
| ID1-K genesis CURRENT.A | 100 | b297e4bae50f803023ee8549ed291710def06567ac451f73fde328b80f67e836 |
| ID1-L OutcomeRoot frame | 108 | 0890ff49e32244f6dda7bebc3b302c1b271e443f8ddf6d7d61f82d6d0418348f |
| ID1-M AllocationEntry frame | 195 | 360056ef18677ccf3951a2441db20642ca5dd388cf01a354fd677cb40d7c2eac |
| ID1-N full Outcome object9 | 367 | 32ca5e0c117498ea7ccf2c37d93216805f6f883527386494aee0cbae99957c76 |
| ID1-O reserve-only manifest | 507 | 076d637f34d46a47fcfbe028db9769b0ffc7cef7f858bcabc5c450174a301b3b |
| ID1-P CURRENT.B | 100 | d059e8328e8edab9f417e9371d0f619cf7dcfb1dd5256c333bc05867c97a7fc8 |

ID1-H is E+F+G exactly; ID1-N is the 64-byte SDBOUT01 header (mask12, WriterID 10..1f, object9) below plus L+M. All other fixture bytes follow. The ID1-D raw bytes are the request-domain digest, not its raw SHA-256 listed in the table.

#### ID1-A Store.meta mode3

```text
53 44 42 4d 45 54 41 31 01 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
20 20 20 20 20 20 20 20 20 20 20 20 20 20 20 20
07 00 00 00 00 00 00 00 03 00 00 00 00 00 00 00
8a 2a 86 2f
```

#### ID1-B create descriptor

```text
08 68 03 02 01 01 03 02 01 01 03 02 01 01 06 05
69 74 65 6d 73 08 53 07 10 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 01 08 3f 08 1c 07 10 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 06
02 69 64 03 02 01 01 01 00 08 1f 07 10 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 02 06 05 70
72 69 63 65 03 02 01 02 02 00
```

#### ID1-C frozen create request

```text
08 d2 01 06 05 44 31 43 2e 31 07 10 01 02 03 04
05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 07 10 01 02
03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 03 01
00 08 a1 01 08 9e 01 07 10 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 01 03 02 01 01 07 12 07
10 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
02 01 00 00 00 03 02 01 01 07 6a 08 68 03 02 01
01 03 02 01 01 03 02 01 01 06 05 69 74 65 6d 73
08 53 07 10 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 01 08 3f 08 1c 07 10 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 01 06 02 69 64 03 02
01 01 01 00 08 1f 07 10 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 02 06 05 70 72 69 63 65 03
02 01 02 02 00
```

#### ID1-D request digest

```text
d5 31 65 74 1a cc 70 c3 23 96 25 d9 64 e0 62 46
00 28 80 b2 ff fe ef c5 f2 dc 3e 69 bd 97 b5 c5
```

#### ID1-E WAL7 header

```text
53 44 42 57 41 4c 30 31 01 00 00 00 40 00 00 00
0a 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
07 00 00 00 00 00 00 00 16 96 8c ee 00 00 00 00
```

#### ID1-F reservation ordinal0

```text
16 00 00 00 8f 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
30 30 30 30 30 30 30 30 30 30 30 30 30 30 30 30
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02
01 00 00 00 00 00 00 00 01 02 03 04 05 06 07 08
09 0a 0b 0c 0d 0e 0f 10 0c 00 00 00 06 0a 64 31
63 2e 63 72 65 61 74 65 50 50 50 50 50 50 50 50
50 50 50 50 50 50 50 50 03 00 00 00 07 01 41 d5
31 65 74 1a cc 70 c3 23 96 25 d9 64 e0 62 46 00
28 80 b2 ff fe ef c5 f2 dc 3e 69 bd 97 b5 c5 7b
67 b9 72
```

#### ID1-G End ordinal1

```text
14 00 00 00 50 00 00 00 01 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
e3 16 45 83 c7 a5 fe 78 af 35 86 da 5e 09 ab 35
2f 7b f0 f5 69 ac 88 08 41 8c 36 96 24 ef 89 f6
ca cf 28 b1
```

#### ID1-I active WAL8 header

```text
53 44 42 57 41 4c 30 31 01 00 00 00 40 00 00 00
0a 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
08 00 00 00 00 00 00 00 29 75 95 b2 00 00 00 00
```

#### ID1-J genesis manifest

```text
53 44 42 4d 41 4e 30 31 01 00 00 00 40 00 00 00
0c 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
01 00 00 00 00 00 00 00 23 4c bf 92 00 00 00 00
01 00 00 00 99 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 10 11 12 13 14 15 16
17 18 19 1a 1b 1c 1d 1e 1f 07 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 1c d3 d2 f2
```

#### ID1-K genesis CURRENT.A

```text
53 44 42 43 55 52 30 31 01 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
00 00 00 00 00 00 00 00 10 11 12 13 14 15 16 17
18 19 1a 1b 1c 1d 1e 1f 01 00 00 00 00 00 00 00
e6 82 c3 6f 86 e7 aa 02 e9 cd 4f 58 f9 bb fa e5
26 98 93 ee a3 95 fa d1 e7 40 f8 ff 4b 8d 68 bb
7d e4 4b f1
```

#### ID1-L OutcomeRoot frame

```text
06 00 00 00 58 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
00 00 00 00 00 00 00 00 10 11 12 13 14 15 16 17
18 19 1a 1b 1c 1d 1e 1f 07 00 00 00 00 00 00 00
01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02
01 00 00 00 00 00 00 00 87 40 4f 5f
```

#### ID1-M AllocationEntry frame

```text
07 00 00 00 af 00 00 00 01 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
30 30 30 30 30 30 30 30 30 30 30 30 30 30 30 30
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02
01 00 00 00 00 00 00 00 01 02 03 04 05 06 07 08
09 0a 0b 0c 0d 0e 0f 10 0c 00 00 00 06 0a 64 31
63 2e 63 72 65 61 74 65 50 50 50 50 50 50 50 50
50 50 50 50 50 50 50 50 03 00 00 00 07 01 41 d5
31 65 74 1a cc 70 c3 23 96 25 d9 64 e0 62 46 00
28 80 b2 ff fe ef c5 f2 dc 3e 69 bd 97 b5 c5 10
11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f 07
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 e2
7b 46 7b
```

#### ID1-N outcome object9 header (concatenate L+M)

```text
53 44 42 4f 55 54 30 31 01 00 00 00 40 00 00 00
0c 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
09 00 00 00 00 00 00 00 fd 23 77 9b 00 00 00 00
```

#### ID1-O reserve-only manifest

```text
53 44 42 4d 41 4e 30 31 01 00 00 00 40 00 00 00
0c 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
02 00 00 00 00 00 00 00 d0 2c 47 81 00 00 00 00
01 00 00 00 a7 01 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
01 00 00 00 00 00 00 00 e6 82 c3 6f 86 e7 aa 02
e9 cd 4f 58 f9 bb fa e5 26 98 93 ee a3 95 fa d1
e7 40 f8 ff 4b 8d 68 bb 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
01 10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e
1f 09 00 00 00 00 00 00 00 02 00 00 00 10 11 12
13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f 09 00 00
00 00 00 00 00 04 00 6f 01 00 00 00 00 00 00 2b
c6 5e ef ff 30 3f 7a dd 3d 35 b3 6a a7 8b 50 cb
d9 d9 32 8f ab b0 1c bb 26 dc 73 87 8b 69 4a 10
11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f 07
00 00 00 00 00 00 00 05 00 47 01 00 00 00 00 00
00 61 23 74 18 6f 68 80 c0 38 36 58 a5 94 6f 6f
3b 32 37 4c e7 c1 45 25 cc 95 f5 fd 06 35 17 b5
8f 01 00 00 00 10 11 12 13 14 15 16 17 18 19 1a
1b 1c 1d 1e 1f 07 00 00 00 00 00 00 00 05 00 47
01 00 00 00 00 00 00 61 23 74 18 6f 68 80 c0 38
36 58 a5 94 6f 6f 3b 32 37 4c e7 c1 45 25 cc 95
f5 fd 06 35 17 b5 8f 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 10 11 12 13 14 15 16 17 18
19 1a 1b 1c 1d 1e 1f 08 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 61 23 74 18 6f 68 80 c0 38
36 58 a5 94 6f 6f 3b 32 37 4c e7 c1 45 25 cc 95
f5 fd 06 35 17 b5 8f 16 a9 d3 d6
```

#### ID1-P CURRENT.B

```text
53 44 42 43 55 52 30 31 01 00 00 00 01 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
01 00 00 00 00 00 00 00 10 11 12 13 14 15 16 17
18 19 1a 1b 1c 1d 1e 1f 02 00 00 00 00 00 00 00
38 c1 c7 49 4c 2d 4b da b8 ce f5 2f 89 d4 d3 04
5f ec cf 7f 43 be 99 e7 3c 8a e5 95 07 29 91 fd
4a b9 39 8d
```

Independent documentary checks: all 16 raw fixture lengths/hashes, header/frame/slot CRC32C using a second table-based formulation, canonical descriptor, exact frozen request and domain digest, reservation and entry scope, H2 and F/E zero, manifest membership and sealed/active chain match. Actual engine, provider and crash qualification remain NotRun.

Controlling design references: [23-durable-file-envelope-draft.md](../design/23-durable-file-envelope-draft.md) · [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [74-d1c-semantic-vectors.md](74-d1c-semantic-vectors.md).

**REQ-544065DE069442A9E2E0-R160-01.** Fixture acceptance MUST check mode-3 suffix placement after the last base fence, frame kind bytes 16 00 and 07 00 as applicable, checked lengths and exact frame checksum coverage, not just decoded H.

**TEST-544065DE069442A9E2E0-R160-01 (NotRun; verifies REQ-544065DE069442A9E2E0-R160-01).** NotRun: Read the two field fragments with a little-endian decoder for count and opaque 16-byte BE H; then splice one before the last base fence (incorrect) and one exactly at the retained base end. Only the latter can contribute to qualification. Test independent complete byte vectors later; existing D1/D1C vectors are unchanged.

**REQ-544065DE069442A9E2E0-R160-02.** The mode3 golden reader and writer MUST reproduce the exact independent ID1-A–P byte set and verify reserve-only H2 coverage separately from logical data frontier, terminal outcomes and old mode1/2 vectors.

**TEST-544065DE069442A9E2E0-R160-02 (NotRun; verifies REQ-544065DE069442A9E2E0-R160-02).** NotRun: independently compare raw hashes and CRC, then remove Entry M from N while preserving recomputed structural framing; refusal despite empty logical data. Replace stored coverage with ordinal beyond verified seal and refuse. Actual qualified barrier/reopen remains a separate fixture.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
