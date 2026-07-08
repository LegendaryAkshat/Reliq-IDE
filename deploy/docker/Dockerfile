# syntax=docker/dockerfile:1

FROM rust:1.85-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p reliq-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/reliq-server /usr/local/bin/reliq-server
ENV RELIQ_SERVER_HOST=0.0.0.0
ENV RELIQ_SERVER_PORT=8787
EXPOSE 8787
CMD ["reliq-server"]
