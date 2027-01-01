FROM rust:bookworm AS build
WORKDIR /src
RUN rustup target add wasm32-unknown-unknown
COPY . .
RUN cargo install dioxus-cli --version 0.7.10 --locked \
 && cd crates/mid-app && dx build --platform web --release \
 && mkdir -p /out && cp -a /src/target/dx/mid-app/release/web/public/. /out/ \
 && cargo build -p mid-server --release --manifest-path /src/Cargo.toml \
 && cp /src/target/release/mid-server /out/mid-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /out/ /app/dist/
COPY --from=build /out/mid-server /app/mid-server
ENV MID_DIST=/app/dist PORT=8080
EXPOSE 8080
CMD ["/app/mid-server"]
