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

## Download a release

GitHub Releases provide x86_64 builds for Linux (`.AppImage`, `.deb`, and `.tar.gz`) and Windows (`.zip`), along with SHA-256 checksums. Linux builds require system graphics and audio libraries, X11 or Wayland, and a Vulkan-capable driver. Windows builds are provided as a portable `.exe` archive.

To create a release, make sure the package versions in the workspace match the version you want to publish, then push a matching version tag. For the current `0.0.1` version:

```sh
git tag -a v0.0.1 -m "Containerium 0.0.1"
git push origin v0.0.1
```

The release workflow builds both platforms and publishes a GitHub Release with generated notes and checksums when a matching version tag is pushed. It can also be run manually by selecting that tag. Future release tags must match the `containerium-ui` Cargo package version.

The GPUI application is in `crates/containerium-ui`; shared settings and domain types are in `crates/containerium-core`; engine APIs are in `crates/containerium-engine`.

## Feature guide

See [docs/FEATURES.md](docs/FEATURES.md) for the application feature map, Docker and Podman differences, settings behavior, and known limitations.

Please follow the [Containerium Code of Conduct](CODE_OF_CONDUCT.md) when participating in the project.

## Origin and license

Containerium is a derivative work based on [Pods](https://github.com/marhkb/pods), originally developed by Marcus Behrendt and contributors. It is distributed under **GPL-3.0-or-later**. See [COPYING](COPYING) for the license terms and retain the applicable copyright and license notices when redistributing this work. Containerium is maintained independently; please direct contributions here rather than opening pull requests against the upstream Pods repository.

## License

Containerium is licensed under GPL-3.0-or-later. See [COPYING](COPYING).
