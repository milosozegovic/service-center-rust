FROM rust:1.100.1-bookworm AS base

# pg_dump and psql matching the server, from the PostgreSQL project's own repository; mold links faster
RUN install -d /usr/share/postgresql-common/pgdg \
    && curl -fsSL -o /usr/share/postgresql-common/pgdg/apt.postgresql.org.asc https://www.postgresql.org/media/keys/ACCC4CF8.asc \
    && echo "deb [signed-by=/usr/share/postgresql-common/pgdg/apt.postgresql.org.asc] https://apt.postgresql.org/pub/repos/apt bookworm-pgdg main" \
        > /etc/apt/sources.list.d/pgdg.list \
    && apt-get update \
    && apt-get install -y --no-install-recommends postgresql-client-18 mold \
    && rm -rf /var/lib/apt/lists/*

RUN rustup component add rustfmt clippy

WORKDIR /app

FROM base AS dev

ARG WATCHEXEC_VERSION=2.8.0
RUN arch="$(uname -m)" \
    && name="watchexec-${WATCHEXEC_VERSION}-${arch}-unknown-linux-musl" \
    && curl -fsSL "https://github.com/watchexec/watchexec/releases/download/v${WATCHEXEC_VERSION}/${name}.tar.xz" \
        | tar -xJ --strip-components=1 -C /usr/local/bin "${name}/watchexec"

# run as the host user, so files written to the bind mount keep the host's ownership on Linux
ARG HOST_UID=1000
ARG HOST_GID=1000

RUN groupadd -o -g "$HOST_GID" dev \
    && useradd -o -m -u "$HOST_UID" -g "$HOST_GID" -s /bin/bash dev \
    && mkdir -p /usr/local/cargo/registry /cargo-build \
    && chown -R dev:dev /usr/local/cargo /cargo-build

# build output lives in a named volume, not the bind mount: compiling into a macOS bind mount is several times slower
ENV CARGO_TARGET_DIR=/cargo-build/target \
    CARGO_BUILD_BUILD_DIR=/cargo-build/build \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=mold" \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=mold"

USER dev

# rebuild and restart on save (ideas/004)
CMD ["watchexec", "--restart", "--stop-signal", "SIGTERM", \
     "--watch", "src", "--watch", "database", "--watch", "lang", "--watch", "Cargo.toml", "--watch", "Cargo.lock", "--watch", ".env", \
     "--", "cargo", "run"]
