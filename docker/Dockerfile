## Builder Stage ##
FROM rust:1.82-bullseye AS builder

# Create app directory and copy sources
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build in release mode
RUN cargo build --release



## Runtime Stage ##
FROM debian:bullseye-slim

# (Optional) Install SSL libraries, if needed
RUN apt-get update && apt-get install -y \
    libssl-dev \
    ca-certificates \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the compiled binary from the builder stage
COPY --from=builder /app/target/release/api-v7 /app/api-v7

# Environment variables
ENV HOST=0.0.0.0
ENV PORT=3000
EXPOSE 3000

# Run the binary
CMD ["/app/api-v7"]
