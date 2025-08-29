.PHONY: help build test run clean docker-build docker-run docker-stop setup-db

# Default target
help:
	@echo "ZTIM (Zero-Trust Identity Mesh) - Available commands:"
	@echo ""
	@echo "Development:"
	@echo "  build        - Build the Rust backend"
	@echo "  test         - Run tests"
	@echo "  run          - Run the backend locally"
	@echo "  clean        - Clean build artifacts"
	@echo ""
	@echo "Docker:"
	@echo "  docker-build - Build Docker images"
	@echo "  docker-run   - Start all services with Docker Compose"
	@echo "  docker-stop  - Stop all Docker services"
	@echo ""
	@echo "Database:"
	@echo "  setup-db     - Setup PostgreSQL database locally"
	@echo ""
	@echo "Utilities:"
	@echo "  help         - Show this help message"

# Development commands
build:
	cargo build --release

test:
	cargo test

run:
	cargo run

clean:
	cargo clean

# Docker commands
docker-build:
	docker-compose build

docker-run:
	docker-compose up -d

docker-stop:
	docker-compose down

# Database setup (requires PostgreSQL to be installed locally)
setup-db:
	@echo "Setting up PostgreSQL database..."
	@echo "Make sure PostgreSQL is running and you have psql installed"
	createdb -U postgres zitm_db || echo "Database already exists"
	psql -U postgres -d zitm_db -f migrations/20240101000000_initial_schema.sql

# Development with hot reload (requires cargo-watch)
dev:
	cargo install cargo-watch || echo "cargo-watch already installed"
	cargo watch -x run

# Format code
fmt:
	cargo fmt

# Check code
check:
	cargo check
	cargo clippy

# Generate documentation
doc:
	cargo doc --open

# Run benchmarks
bench:
	cargo bench

# Security audit
audit:
	cargo audit

# Update dependencies
update:
	cargo update

# Install development dependencies
install-dev:
	cargo install cargo-watch
	cargo install cargo-audit
	cargo install cargo-tarpaulin

# Run with specific environment
run-dev:
	RUST_LOG=debug cargo run

run-prod:
	RUST_LOG=info cargo run --release
