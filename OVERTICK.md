# overtick's fork of rusty_v8

Builds the `v8` crate's V8 library for [overtick](https://github.com/Xerxes-2/overtick), with pointer compression and from a newer V8 patch release than upstream has rolled.

It starts from [flitsinc/rusty_v8](https://github.com/flitsinc/rusty_v8) `v158.1.0-biscuit.2`, whose fixes to `tests/` it keeps:

- The Rust code is unchanged from the upstream tag `v158.1.0`. The `v8` submodule moves, and is patched.
- `v8` is the tag `15.8.62.113-denoland-2d544b1e82b34979b3a4` of `denoland/v8`: upstream V8 `15.8.62.113` plus Deno's four patches. flitsinc's own commit has the same tree.
- `patches/v8-memory-global.patch` is in the builds after `v158.1.0-overtick.2`. Many Screeps bots replace the global `Memory` on every tick, and V8 then throws away all optimized code that reads it. With the patch that code stays. The idea is from [Krebs](https://github.com/DefaultO/krebs). `tests/overtick_memory.rs` tests it. After a move of `v8`, check in a local build that it still applies (`git -C v8 apply "$PWD"/patches/*.patch`) and that nothing calls `GetConstantHint`, which would crash on `Memory`.
- `wasm_streaming_callback` in `tests/test_api.rs` pumps the message loop after `finish()`: since V8 15.8.62.84 stream completion runs in a foreground task.
- `clear_all_context_slots` is in `tests/slots_snapshot.rs`, a test process of its own: beside the other slot tests it crashed on Apple Silicon.

`.github/workflows/overtick-release.yml` builds `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` (cross-compiled, tested on an arm64 runner), both with `v8_enable_pointer_compression`. It runs the crate's tests, attests build provenance and, on a tag `v<crate version>-overtick.<n>`, publishes the files with `SHA256SUMS`. Upstream has no such library for `aarch64-unknown-linux-gnu`. It has one for macOS, which is not built here: GitHub rarely has a macOS runner free.

To use it, keep the crate from crates.io and set `RUSTY_V8_MIRROR='https://github.com/Xerxes-2/rusty_v8/releases/download/v{version}-overtick.2/{file}'`: with `{version}`, a build with another version of the crate fails instead of taking this library.

`.github/workflows/overtick-tests.yml` runs overtick's own tests on arm64 with the published library.
