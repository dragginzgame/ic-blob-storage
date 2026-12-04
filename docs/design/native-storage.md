# Historical OP storage — Blob 0.104.0

A populated 0.104.0 installation retains its original Wasm and OP heap.
Current hosts use [stable storage](stable-storage.md). Keep the consumed
enrollment probe and its original requests under their separate disposition.
[Storage #1](https://github.com/dragginzgame/ic-storage/issues/1)

## Artifact preparation

For the OP upgrade-refusal fixture, use the prepared standalone Wasm from
the exact 0.104.0 tag and lockfile. If rebuilding it, run that revision’s
`make build-host` in the predecessor checkout. Its artifact record selects
the output of Storage’s prepare/admit transform. Preserve the prepared hash.
Supply that artifact as `BLOB_OP_WASM` in the current
[refusal test](stable-storage.md#qualification).

The [original OP contract and build recipe](https://github.com/dragginzgame/ic-blob-storage/blob/98344f1e8ce697ca37f57a1f81d8b97928afe3f9/docs/design/native-storage.md#artifact-preparation)
records the required memory layout, transformation and retained artifacts.
