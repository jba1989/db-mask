
FROM rust:1-bookworm as builder

WORKDIR /usr/src/app
COPY . .

# Build the release binary
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/src/app/target/release/db-mask-server /usr/local/bin/db-mask-server

# Set the working directory
WORKDIR /usr/local/bin

EXPOSE 3000

CMD ["db-mask-server"]
