# Distribute prebuilt dt releases and cache the project version for Git hooks

GitHub Actions will build the [Rust CLI](0007-rust-cli-for-ticket-delivery.md) for x64 and ARM64 on Windows, Linux and macOS at release time. Each GitHub Release will include all six binaries and a `SHA256SUMS` file. The installer will detect the host OS and CPU, download the matching binary and verify its SHA-256 checksum before use.

## Project hooks

Each project records the required version and checksums for supported platforms. Project setup downloads and verifies the matching binary once, then caches it locally. Git hooks use that cache offline so contributors can run the same guards without installing the skill, an agent, Node.js or a Rust toolchain.

Upgrading the global skill leaves each project's pinned hook version unchanged. Update the pin and checksums only on an explicit project upgrade. If the pinned executable is missing or fails checksum verification, the hook blocks the Git operation and prints the reason and the setup command to repair the cache.
