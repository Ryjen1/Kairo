# kairo on Aomi SDK 8

`plugin/` builds the read-only `kairo-aerodrome` package (`0.1.0`, engine `^1.0`, `aomi:package@1.0.0`). Its Cargo workspace is isolated from the native SDK 0.1.19 plugin in `plugins/aerodrome/`. The [project manifest](../aomi.toml) declares a public read-only agent extending `aomi/main` on Base. Neither the legacy plugin nor the web app uses this new package.

| Tool (package-local name) | Behavior |
| --- | --- |
| `get_positions(wallet)` | Reads the same six curated Aerodrome pairs using public Base view calls through the Aomi host. Returns nonzero wallet/staked LP positions with the legacy fields, plus `complete` and `failures`. |
| `propose_action(...)` | Accepts the same six kinds and snake_case inputs. Returns `status: "draft"`, `saved: false`, `executed: false`, and the applicable camelCase fields under `draft`. There is no HTTP, chain read, simulation, policy check, receipt, or execution. |
| `get_receipt(hash)` | `GET https://kairo.dev/api/receipts/{hash}` for an existing public receipt. The hash must be `0x` plus 64 hex digits. It returns the matching upstream receipt unchanged and distinguishes the API's not-found response from upstream failures. |

The pairs are volatile and stable WETH/USDC, volatile cbETH/WETH, stable USDC/USDbC, volatile WETH/AERO, and volatile USDC/AERO. This is not a full portfolio scan. A required read failure skips only that pair and records the failed read and pair (with the pool address when known). A failed reward read leaves `earnedAero: null` without discarding the position. DefiLlama prices are public; if unavailable, the legacy static estimates are kept and marked `static_price_fallback`. Never interpret `complete: false` with an empty `positions` list as no positions.

Drafts preserve the legacy defaults of 0 bps APR delta for rebalances and 50 bps slippage for swaps. Inputs and defaults are not verified quotes or simulation results. No draft includes a receipt, proposal ID, transaction data, or placeholder token addresses.

**Not ported:** The legacy `get_policy` route calls `getOrCreatePolicy` and can write a default policy. The `/api/gauges` route needed by `get_gauge_signal` is absent. `get_receipt` stays on the legacy default host; its live deployment has not been verified.

There are no package secrets. The sandbox grants Base read access and HTTP to `coins.llama.fi` and `kairo.dev`; the component sends only GETs to those two hosts. It has no write ABI or transaction staging or signing path.

## Build and test offline

Install the pinned tools from the repository root:

```sh
rustup toolchain install 1.98 --profile minimal --component rustfmt --target wasm32-wasip2
npm install -g @aomi-labs/cli@2.0.1
export PATH="$(dirname "$(rustup which --toolchain 1.98 cargo)"):$PATH"
aomi --version
```

Use the official SDK 8-compatible build core (`2.0.2`, reports `aomi-build-core 8.0.0`). The core bundled with CLI `2.0.1` still expects `package.world`; do not add that field to the SDK 8 manifest.

```sh
# Apple Silicon; use linux-x64 on Linux x64.
platform=darwin-arm64
core_dir="$(mktemp -d)"
npm pack "@aomi-labs/build-core-$platform@2.0.2" --pack-destination "$core_dir"
tar -xzf "$core_dir/aomi-labs-build-core-$platform-2.0.2.tgz" -C "$core_dir"
export AOMI_BUILD_CORE="$core_dir/package/bin/aomi-build-core"
"$AOMI_BUILD_CORE" --version
```

With Cargo dependencies cached (`cargo fetch --locked` on a first setup), run from `plugin/`. On macOS add the Rust sysroot's library directory for the linker, and build directly with Cargo before running Aomi. Skip the `DYLD_LIBRARY_PATH` line on Linux.

```sh
cd plugin
export DYLD_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
export CARGO_NET_OFFLINE=true
cargo fmt --all --check
cargo test --locked --offline
cargo build --locked --offline --release --target wasm32-wasip2
aomi build doctor --root .. --package kairo-aerodrome
aomi build test --root .. --package kairo-aerodrome
```

The component is `plugin/target/wasm32-wasip2/release/kairo_aerodrome.wasm`. Doctor may warn about the intentionally generic `plugin/` folder. Native tests and the WASM sandbox run the same [fixtures](fixtures/), recording exact chain reads and HTTP exchanges using synthetic wallets, balances, quotes, and receipts. They exercise all six drafts without I/O, verified-empty and incomplete scans, reward and price failures, and receipt validation. No credentials, funds, signatures, or live reads are used in these tests.
