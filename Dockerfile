FROM --platform=$BUILDPLATFORM docker.io/tonistiigi/xx:1.10.0@sha256:40fe21f44bb8cddf1eb1226db190d0a984118f62ee02a91b77d99448d28264a6 AS xx

FROM --platform=$BUILDPLATFORM docker.io/library/node:26-alpine@sha256:5f34ae846dc28d3666d2929d94301a3cf79ca946c36f467525ee869dfb171e33 AS interface

WORKDIR /build

COPY package.json package-lock.json ./

RUN npm ci --ignore-scripts --no-audit --no-fund

COPY vite.config.js ./
COPY project.inlang ./project.inlang
COPY messages ./messages
COPY ui ./ui

RUN npm run build

# ! The Rust version `rust-toolchain.toml` pins: change both together.
FROM --platform=$BUILDPLATFORM docker.io/library/rust:1.100.1-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32 AS build

COPY --from=xx / /

RUN apk add --no-cache \
    clang \
    lld \
    cmake \
    make \
    perl \
    tzdata

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY guard-app ./guard-app
COPY guard-core ./guard-core
COPY guard-server ./guard-server
COPY src-tauri/Cargo.toml src-tauri/tauri.conf.json ./src-tauri/

# ! Cargo wants every workspace member: an empty stand-in for the desktop one is enough.
RUN mkdir -p src-tauri/src \
    && touch src-tauri/src/lib.rs \
    && echo 'fn main() {}' | tee src-tauri/src/main.rs src-tauri/build.rs

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cargo fetch --locked

COPY --from=interface /build/ui/dist ./ui/dist

ARG TARGETPLATFORM

RUN xx-apk add --no-cache \
    musl-dev \
    gcc

# ! The target cache outlives this build and cargo trusts file times: a source older than the
# artifacts there (a checkout of an older commit) would ship another commit's binary.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target,id=steam-guard-target-$TARGETPLATFORM \
    find . -path ./target -prune -o -type f -exec touch {} + \
    && xx-cargo build --release --locked -p guard-server \
    && xx-verify --static "target/$(xx-cargo --print-target-triple)/release/steam-guard-server" \
    && cp "target/$(xx-cargo --print-target-triple)/release/steam-guard-server" / \
    && mkdir -p /owned/data

FROM scratch AS runner

LABEL org.opencontainers.image.source="https://github.com/SunkwiBOT/steam-guard-desktop" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.title="Steam Guard Desktop"

COPY --from=build /steam-guard-server /steam-guard-server

# ! `TZ` names one of these: without them, the log is in UTC whatever it says.
COPY --from=build /usr/share/zoneinfo /usr/share/zoneinfo

COPY --from=build --chown=65532:65532 /owned /

COPY LICENSE THIRD_PARTY_LICENSES.md /licenses/

ENV HOST=0.0.0.0 \
    PORT=8080 \
    DATA_DIR=/data \
    SGD_CONTAINER=docker

USER 65532:65532

EXPOSE 8080

VOLUME ["/data"]

HEALTHCHECK --interval=60s --timeout=5s --start-period=15s --retries=3 \
    CMD ["/steam-guard-server", "healthcheck"]

ENTRYPOINT ["/steam-guard-server"]
