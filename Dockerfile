FROM rust:alpine AS builder

WORKDIR /app

# Install musl-dev for static linking
RUN apk add --no-cache musl-dev

# Copy dependency files
COPY Cargo.toml Cargo.lock ./

# Create dummy src to cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

RUN cargo build --release

# Copy source and build
COPY src ./src

RUN touch src/main.rs && cargo build --release

# Strip binary to reduce size
RUN strip ./target/release/echo-server

FROM alpine:latest

RUN apk add --no-cache ca-certificates

WORKDIR /app

COPY --from=builder /app/target/release/echo-server .

EXPOSE 3000

CMD ["./echo-server"]
