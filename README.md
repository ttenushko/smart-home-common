# smart-home-common

Shared Rust building blocks for ESP32 smart-home firmware and services
(logger, worker, time ports).

Used as a git submodule at `firmware/common` by the smart-home firmware
repositories (e.g. `smart-home-light-sensor`, `smart-home-presense-sensor`,
`smart-home-voice`). Firmware workspaces depend on the crates by path
(`../common/crates/common-*`) and remain self-contained: when building from
`firmware/`, the crates below are built as part of the firmware workspace with
its toolchain and target.

## Crates

| Crate | Purpose |
|---|---|
| `crates/common-domain` | `#![no_std]` + `alloc`, zero dependencies: `common` (`Error`), ports for `logger` (`Log`, `LogFactory`, `LogWatcher`, `LogLevel`, `LogRecord`, `LogWatcherHandle`, `log_*!` macros), `time` (`TimeProvider`, `Delay`) and `worker` (`Worker`, `Cancellation`, `CancellationToken`, `LaunchMode`, `TaskHandle<R>`) |
| `crates/common-data` | `std` adapters: `logger` (`LogFactoryImpl` with `LogWatcherGuard` handle, `ConsoleLogWatcher`, `EspLogWatcher` on ESP-IDF), `worker` (thread-pool `Worker` with `TaskGuard` handle, `StdCancellationToken`, `CancellationWatcher`), `time` (`MonotonicTimeProvider`, `SystemTimeProvider`, `TimerDelay`) |
| `crates/common-test` | Shared fakes (`RecordingWatcher`, `LogRecord`, `FakeTimeProvider`), `support` helpers and tests for the crates above |

## Development

Host tests (no ESP-IDF needed — ESP-IDF specific code is behind
`cfg(target_os = "espidf")`):

```bash
cd ~/projects/smart-home-common
cargo test
```

ESP-IDF compilation is verified from a firmware repository that embeds this
repo as `firmware/common`:

```bash
cd ~/projects/smart-home-light-sensor/firmware
cargo build --release -p light-sensor-app --target riscv32imac-esp-espidf
```

## Conventions

- `common-domain` stays dependency-free and `no_std` + `alloc`.
- Tests live in `common-test` (or in the owning crate when they do not need
  fakes); ESP-IDF only code is gated with `#[cfg(target_os = "espidf")]`.
- Code and commits in English.

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your
option.
