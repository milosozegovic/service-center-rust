# The upload-ready package (ideas/021), built by docker/release/build.sh from a clean copy of the repository, for the
# processor of the platform it's built for.

FROM node:24-slim AS spa

WORKDIR /frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci --no-fund --no-audit
COPY frontend/ ./
RUN npx ng build

# a static musl binary, which runs on any 64-bit Linux with this processor (ideas/010)
FROM rust:1.100.1-bookworm AS app

RUN apt-get update && apt-get install -y --no-install-recommends musl-tools && rm -rf /var/lib/apt/lists/*
RUN rustup target add "$(uname -m)-unknown-linux-musl"

WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    target="$(uname -m)-unknown-linux-musl" \
    && cargo build --release --locked --target "$target" \
    && cp "target/$target/release/service-center" /service-center \
    && strip /service-center

FROM debian:bookworm-slim AS package

ARG VERSION
RUN test -n "$VERSION"

WORKDIR /package/service-center-${VERSION}
COPY --from=spa /frontend/dist/service-center/browser/ public/
COPY public/ public/
RUN mkdir -p resources/spa storage/app/backups storage/framework storage/logs bin docs \
    && mv public/index.html resources/spa/index.html \
    && echo "$VERSION" > VERSION
COPY --from=app /service-center service-center
COPY .env.production.example ./
COPY bin/deploy bin/
COPY docs/deployment.md docs/
COPY deploy/ deploy/
RUN tar --owner=0 --group=0 --numeric-owner -czf "/service-center-${VERSION}.tar.gz" -C /package "service-center-${VERSION}"

FROM scratch

ARG VERSION
COPY --from=package /service-center-${VERSION}.tar.gz /
