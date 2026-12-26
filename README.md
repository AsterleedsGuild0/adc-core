# adc-core

Shared MIT-licensed Rust core library for [ArknightsDamageCollector](https://github.com/AsterleedsGuild0/ArknightsDamageCollector) and compatible Windows x64 JSONL v5 collectors.

## Modules

- `protocol`: JSONL v5 wire constants, lifecycle events (`adc-state`), camera pose types, default executable names, and structured fallback exit codes (`10` unsupported client, `11` hook denied).
- `record`: Snapshot frame/board/instance types, `RoundHistory` (with `resume()` / `reset()`), and buffered `Recorder` with 256 KiB line limit and optional best-effort archive fallback.
- `battle`: Read-only `2.8.01` Garrison Protocol battle context decoder (`Session`/`FetchPlan` prefetching, local-only and all-seat `all_units` placement, `StatsMode::LightSteady` with full 16-byte `ListDict` header verification, and `BoardMode::{LocalOnly, AllSeats, Skip}`).
- `stream` & `worker`: Platform-independent stream ordering/deduplication and worker message classification.
- Windows x64 (`#[cfg(windows)]`):
  - `clients` & `windows`: Official `Arknights.exe` discovery, local-drive / x64 PE / Hypergryph Authenticode verification, and caller-configurable process access masks (`Game::attach` / `Game::attach_with_access`).
  - `mutex`: Two-level named mutexes (`Local\ArknightsDamageCollector` session lock and `Local\ArknightsInstanceCollectorHook-<pid>` per-PID hook lock).
  - `camera_link`: Lock-free seq-lock shared memory channel (`ARKNIGHTS_DAMAGE_CAMERA_LINK`) between collectors and `arknights-damage-overlay`.
  - `sampling`: High-resolution waitable timer `Clock`, 60 Hz `CameraReader`, and `Sampler`.
  - `uac`: Authenticated SDDL named-pipe UAC elevation transport (`Session`/`Writer` for read-only workers and generic `ChannelSession`/`ChannelWorker` for custom elevated workers).

## Verification

```sh
cargo test
```

## License

Licensed under the MIT License; see [LICENSE](LICENSE).
