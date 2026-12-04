# Standalone capacity qualification

Run `make install-tools` to prepare the simulator, then `make test-capacity`.
The [installed test](../../qualification/ic-blob-storage-tests/tests/capacity.rs)
builds its workload on three disposable hosts: 64 distinct objects, 64 uses of
one object and 64 unconsumed reservations. Each reaches the 64-upload and
64-reference lifetime limits. Cleanup and inspection must still work when
full. A drained ordinary upgrade must preserve the original declarations,
reference dispositions and declared exposure. Releasing a reference does
not free its historical slot. [Current storage contract](stable-storage.md)

The test reports allocated stable and Wasm memory, instruction-execution
charges in cycles, and total cycle debit. It exercises local declarations
without transferring file bodies. Raw instruction counts, sustained churn
and provider charges require separate evidence.

## Historical measurements

| Storage used by the witness | Allocated stable memory | Allocated Wasm memory |
| --- | ---: | ---: |
| 0.78.0 stable directory | 256 KiB | 1,152–1,216 KiB |
| 0.76.2 retained OP heap | 0 | 40 MiB |
| 0.74.1 stable layout | 640 KiB | 1,152–1,216 KiB |

These values belong to their original builds. Use the current test for a
measurement of a replacement host. The [0.74.1 samples](standalone-capacity.tsv)
and [original measurement report](https://github.com/dragginzgame/ic-blob-storage/blob/0fcf45b52df9ca8af44a31df5e27f0b5f1979bb4/docs/design/standalone-capacity.md)
retain the workload, per-operation charges, hashes and evidence locations.
