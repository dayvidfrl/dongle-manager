# Dongle Manager

A standalone Rust and Slint reconstruction of the Dongle Manager desktop workflow. This initial release simulates a USB device in memory using two fictional demo profiles. Driver checks report the mock device's requirements, and the activity log shows the last 100 events from the current session. No physical dongle, administrator rights, or third-party software is required.

## Build and run

Install stable Rust (tested with 1.100.1) and your target's linker. On Windows, the standard MSVC Rust toolchain uses Visual Studio Build Tools with the Desktop development with C++ workload.

```sh
cargo run --locked
cargo test --locked
cargo build --locked --release
```

Run just the state and log tests with `cargo test --locked --no-default-features`.

## License

The reconstruction is licensed under GPL-3.0-only. The source was newly written with the original owner's permission to open-source Dongle Manager. Slint is used under its GPLv3 option. The distribution contains the reconstruction and fictional test data.
