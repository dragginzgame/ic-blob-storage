# Current status — 2026-12-05

**0.118.6 is published** for all five product crates. All 17 release stages
passed. Each downloaded archive matched the crates.io index checksum and the
locally prepared archive. Local evidence is in
`target/01186-release/registry-verified.json`, `target/publication/provenance-01186/`
and `target/validation/blob.IuS3A7/proof.json`.
[Release tag](https://github.com/dragginzgame/ic-blob-storage/tree/v0.118.6) ·
[Release CI](https://github.com/dragginzgame/ic-blob-storage/actions/runs/47521864195)

## Next action — Toko staging project

Toko staging obtained a certificate, then received HTTP 403 at tree admission.
The external account lookup returned `NotAuthorized`. The project’s current
Cashier balance is unknown. Follow the certificate back to its project owner
and inspect Cashier as that project. Any later self-payment requires the
creator’s authorization. Funded upload and verified readback remain downstream.
[Cashier diagnosis and self-funding procedure](../operations/storage-inspection.md#gateway-403-for-a-missing-project-account)

The November rewrite probe below is a separate installation with a consumed
creation budget. Keep its owner, claims and funds with that experiment.
Caffeine calls and the named signer require a concrete bounded operation and
durable custody of possible effects. Outreach, key export, automatic retry,
reset and replacement owners are outside that authority.

## Open boundaries

- Cashier still needs a receipt or idempotency key known before top-up dispatch.
  Revisit recovery when the provider documents an attempt-specific outcome, lookup
  permissions and retention. Until then, Project keeps ambiguous payments blocked.
  [Lost-reply investigation and rehearsal](../operations/storage-inspection.md#lost-top-up-replies) ·
  [Project recovery](https://github.com/dragginzgame/toko/issues/214)
- D0 remains open for enrollment, namespace scope, enforced limits, proof
  recovery/lifetime and charge closure. D1 and D3 have partial local evidence.
  D2 still needs a positive live upload and verified read. Keep declared-byte
  accounting and unresolved exposure. [Provider contract](../design/caffeine-contract-review.md)
- The [embedding adapter](../../crates/ic-blob-storage/README.md#embedding-the-caffeine-upload-update)
  accepted the SDK 1.1.2 request for its reserved uploader in installed qualification.
  Canic documents typed endpoint schemas and an installed named-child fleet
  creation, upgrade and callback-recovery journey. Whole-fleet configured
  arguments and live transfer remain open. [Canic adapter handoff](../design/application-boundary.md#canic-adapter-handoff)
- Preserve incompatible installations on their original backing and artifacts,
  and earlier certificate/transfer claims with their original CLI. The 0.103.3
  stable image, 0.104.0 OP heap and consumed probe require separate disposition.
  [Storage contract and refusal evidence](../design/stable-storage.md) ·
  [Storage #1](https://github.com/dragginzgame/ic-storage/issues/1) ·
  [Storage #6](https://github.com/dragginzgame/ic-storage/issues/6)
- Revisit [Blob #6](https://github.com/dragginzgame/ic-blob-storage/issues/6) when the provider supplies the
  [catalogue completion witness](../design/caffeine-contract-review.md#catalogue-completion-and-recovery).
- Release-tooling maintenance should evaluate IC Build 0.87.8 against the pinned
  0.73.0 editor using the two-lock metadata fixture.
- API and persistence remain experimental. Finite history bounds sustained use.
  Controller snapshot continuity, browser profile rollback and multi-device
  custody remain open.

## Rewrite probe custody — consumed, preserve original records

- Mint completed: **50,000,000,009,024 cycles**, **30.60553552 ICP** including fee;
  ICP block **40446894**, mint block **17206042**. Original requests/results:
  `.operations/mint-50t-20261115/`. Do not repeat.
- Payer funding completed: **10.1B debit**, **9.9B Cashier credit**; transfer
  **17206169**, notification **17206177**. `.operations/caffeine-enrollment-01007/`
  owns custody. Zero overdraft, null target and no relationships were reported;
  null selects the default refill target. The deposit address was emptied. Payer credit is not gateway/owner capacity.
- Existing owner: **`mjjg7-wqaaa-aaaai-ayghq-cai`**, creation block **17206696**;
  sole controller `canic-mainnet`, principal
  `o5trf-oqyg7-cawjp-xs4pw-aomb3-iwki5-hyezf-qahfz-j3ffd-jh4fc-oqe`.
  Acknowledged create request selected 13-node application subnet beginning `brlsh`.
  Debit **1.0001T**, source balance afterward **49,404,879,124,210 cycles**; the
  original **1.0102T source budget is fully consumed**. Creation custody:
  `.operations/caffeine-owner-01008/`. Reuse this owner; never recreate or top up
  merely because provider admission remains unresolved.
- Probe installation completed: one `install`, module SHA-256
  `4fc165878bd4d4ab6334d93ec56114df64309ca79cb9088e2c44a7bafee4e0fe`, 329,459 bytes.
  Status reported **498,369,997,713 cycles**, unchanged sole controller. Existing
  owner funds paid execution; no additional source debit. Replicated inspection
  confirmed expected owner/operator, Cashier `72ch2-fiaaa-aaaar-qbsvq-cai`, target
  **1B**, **no attempt and no outcome at installation**. `.operations/caffeine-install-01008/`
  retains exact module/source hashes, original/routed signed install, read request,
  dispatch claims and results. Routing metadata was corrected before submission
  per icp 1.6.0's format; signed content stayed unchanged. No reinstall fallback.

- Temporary relationship experiment completed in `.operations/caffeine-link-01008/`:
  one 1B daily-allowance link allocated **1B immediately**, before the probe call;
  payer audit **1416836** identifies `RelationshipAdd`. The single zero-attachment
  owner call returned **`Err(TopUpWithoutCycles)`**, retained across a separate
  replicated inspection. One explicit removal returned `Ok`; relationship absence
  was read back. Last observed balances were **8.9B payer / 1B owner**, plus a Cashier-reported gateway
  budget **166,666,666** with zero usage. Removal did not refund or close credit.
  Preserve all 59 retained files/hashes, including the static artifact and exact
  signed requests. No additional funding, certificate or object was introduced.

- Negative gateway read: `.operations/caffeine-gateway-01008/` retains one bounded
  GET for a never-issued root, **404 / 92 bytes**, no redirect; callback-version
  query returned null. No certificate, write or retry. This does not qualify
  upload admission or project scope; `X-Dry-Run` remains unqualified and unused.

Two bodyless public PUT preflights returned HTTP 200 with the required CORS headers;
`.operations/caffeine-preflight-010010/` retains raw replies/hashes, no objects or proof.
All seven custody directories are private/Git-ignored, not disposable build output.
A requested target balance is not an enforced liability cap. Mainnet/root-key
selection is explicit; the existing named signer was used without exporting keys.
