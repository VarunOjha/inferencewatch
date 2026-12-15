# Development image: Rust toolchain + Node, so nothing is needed on the host.
FROM rust:1.99-bookworm
RUN rustup component add rustfmt clippy \
 && curl -fsSL https://deb.nodesource.com/setup_24.x | bash - \
 && apt-get install -y --no-install-recommends nodejs \
 && rm -rf /var/lib/apt/lists/* \
 && mkdir -p /cargo-home /target && chown 1000:1000 /cargo-home /target
ENV CARGO_HOME=/cargo-home CARGO_TARGET_DIR=/target PATH=/usr/local/cargo/bin:$PATH HOME=/tmp
WORKDIR /src
