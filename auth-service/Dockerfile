# ---------- Build Stage ----------
    FROM rust:1.75 as builder

    WORKDIR /app
    
    # Cache dependencies
    COPY Cargo.toml Cargo.lock ./
    RUN mkdir src
    RUN echo "fn main() {}" > src/main.rs
    RUN cargo build --release
    RUN rm -rf src
    
    # Copy actual source
    COPY src ./src
    
    # Build real app
    RUN cargo build --release
    
    # ---------- Runtime Stage ----------
    FROM debian:bookworm-slim
    
    WORKDIR /app
    
    # Install required libs (for TLS, etc.)
    RUN apt-get update && apt-get install -y \
        ca-certificates \
        && rm -rf /var/lib/apt/lists/*
    
    # Copy compiled binary
    COPY --from=builder /app/target/release/rust-auth .
    
    # Run app
    CMD ["./rust-auth"]