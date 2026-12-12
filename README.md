# Containerium

Containerium is a desktop application for managing Podman and Docker containers, pods, images, and volumes. It is written in Rust and uses GPUI.

## Build and run

Install Rust and the native development libraries required by GPUI for your platform, then run:

```sh
cargo run
```

Check the workspace with:

```sh
cargo check --workspace
```

The GPUI application is in `crates/containerium-gpui`; shared settings and domain types are in `crates/containerium-core`; engine APIs are in `crates/containerium-engine`.

## Feature guide

See [docs/FEATURES.md](docs/FEATURES.md) for the application feature map, Docker and Podman differences, settings behavior, and known limitations.

Please follow the [Containerium Code of Conduct](CODE_OF_CONDUCT.md) when participating in the project.

## Origin and license

Containerium is a derivative work based on [Pods](https://github.com/marhkb/pods), originally developed by Marcus Behrendt and contributors. It is distributed under **GPL-3.0-or-later**. See [COPYING](COPYING) for the license terms and retain the applicable copyright and license notices when redistributing this work. Containerium is maintained independently; please direct contributions here rather than opening pull requests against the upstream Pods repository.

## License

Containerium is licensed under GPL-3.0-or-later. See [COPYING](COPYING).
