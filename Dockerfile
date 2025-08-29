# Use the official Rust image as a builder
FROM rust:1.75-slim as builder

# Set working directory
WORKDIR /usr/src/zitm

# Copy the manifests
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies only (this layer will be cached)
RUN cargo build --release

# Remove the dummy main.rs and copy the real source code
RUN rm src/main.rs
COPY . .

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create a non-root user
RUN useradd -r -s /bin/false zitm

# Set working directory
WORKDIR /app

# Copy the binary from builder stage
COPY --from=builder /usr/src/zitm/target/release/zitm-backend /app/zitm-backend

# Copy configuration files
COPY --chown=zitm:zitm config/ /app/config/

# Change ownership of the binary
RUN chown zitm:zitm /app/zitm-backend

# Switch to non-root user
USER zitm

# Expose port
EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# Run the binary
CMD ["./zitm-backend"]
