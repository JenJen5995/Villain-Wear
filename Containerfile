# Build container used for the Villain Wear Linux binary (image tag vw-build:24.04).
# Recorded from the "podman build -q -t vw-build:24.04 -" heredoc in the build session
# (it was not stored in the PengVIn repository); matches `podman history` of the image.
# Base: docker.io/library/ubuntu:24.04 (local image digests ubuntu@sha256:562111b8...,
# ubuntu@sha256:9a04f13b...; the image used for the release was created 2026-12-17 23:40 UTC).
# Rust is NOT in the image: the toolchain (rustc/cargo 1.100.1) is mounted from the host
# through $HOME/.cargo/bin (rustup, pinned by rust-toolchain.toml).
FROM docker.io/library/ubuntu:24.04
RUN apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq gcc libc6-dev pkg-config libcurl4t64 ca-certificates >/dev/null && rm -rf /var/lib/apt/lists/*
