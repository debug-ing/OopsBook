.PHONY: build run test test-unit test-integration clean check

help:
	@echo "Available commands:"
	@echo ""
	@echo "  make build              Build the project"
	@echo "  make release            Build optimized release version"
	@echo "  make run                Run the project"
	@echo "  make test               Run all tests"
	@echo "  make test-unit          Run unit tests"
	@echo "  make test-integration   Run integration tests"
	@echo "  make check              Build and run all tests"
	@echo "  make clean              Clean build artifacts"
	@echo "  make help               Show this help message"
	@echo ""

# Build the project
build:
	cargo build

# Build optimized release version
release:
	cargo build --release

# Run the project
run:
	cargo run

# Run all tests
test:
	cargo test

# Run unit tests
test-unit:
	cargo test --lib

# Run integration tests
test-integration:
	cargo test --test '*'

# Run build and all tests
check:
	cargo test
	cargo build

# Remove build artifacts
clean:
	cargo clean
