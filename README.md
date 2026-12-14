# Containerium

Containerium is a Rust desktop application built with GPUI for managing Podman and Docker containers, pods, images, and volumes.

## Download

Download the latest release from [GitHub Releases](https://github.com/MasYaaz/Containerium/releases). Linux x86_64 packages are provided as AppImage, `.deb`, and `.tar.gz`; Windows x86_64 is provided as a portable `.zip`. Each release includes SHA-256 checksums.

Linux packages require a compatible graphics driver and system libraries for the desktop environment. The AppImage and `.deb` include the application binary; the `.tar.gz` is a portable binary archive.

## Build from source

Install Rust and the native development libraries required by GPUI for your platform, then run:

```sh
cargo run -p containerium-ui
```

Check the workspace with:

```sh
cargo check --workspace
```

The GPUI application is in `crates/containerium-ui`; shared settings and domain types are in `crates/containerium-core`; Docker and Podman engine APIs are in `crates/containerium-engine`.

## Release process

The workspace is currently at version `0.0.2`. Release tags must match the `containerium-ui` Cargo package version. To publish this version:

```sh
git tag -a v0.0.2 -m "Containerium 0.0.2"
git push origin v0.0.2
```

Pushing a matching version tag starts the GitHub Actions workflow, which builds Linux and Windows packages and publishes a GitHub Release with generated release notes and checksums. The workflow can also be started manually for an existing tag.

## Documentation and contributing

See [docs/FEATURES.md](docs/FEATURES.md) for the feature map, Docker and Podman differences, settings behavior, and known limitations. Please follow the [Code of Conduct](CODE_OF_CONDUCT.md) when participating in the project.

## Origin and license

Containerium is an independently maintained derivative work based on [Pods](https://github.com/marhkb/pods), originally developed by Marcus Behrendt and contributors. It is distributed under **GPL-3.0-or-later**. See [COPYING](COPYING) for the license terms. Retain applicable copyright and license notices when redistributing this work, and direct contributions to this repository rather than opening pull requests against upstream Pods.
