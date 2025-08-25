.PHONY: all build test devnet-up devnet-down clean lint fmt help

# Default target
all: build

# Build all components
build:
	@echo "🚀 Building FHE Swap components..."
	@./scripts/build.sh

# Build only Rust components
build-rust:
	@echo "🔧 Building Rust components..."
	@cargo build-all-features

# Build only TypeScript SDK
build-ts:
	@echo "📦 Building TypeScript SDK..."
	@cd sdk && npm install && npm run build

# Run tests
test:
	@echo "🧪 Running tests..."
	@echo "Testing solana-program..."
	@cd solana-program && anchor test
	@echo "Testing guardian..."
	@cd guardian && cargo test
	@echo "Testing sdk..."
	@cd sdk && npm test

# Start devnet environment
devnet-up:
	@echo "🐳 Starting devnet environment..."
	@./scripts/devnet_validator.sh

# Stop devnet environment
devnet-down:
	@echo "🛑 Stopping devnet environment..."
	@docker-compose down

# Clean all build artifacts
clean:
	@echo "🧹 Cleaning build artifacts..."
	@cargo clean
	@cd sdk && rm -rf node_modules dist
	@rm -rf target

# Run linting
lint:
	@echo "🔍 Running linters..."
	@cd solana-program && cargo clippy -- -D warnings
	@cd guardian && cargo clippy -- -D warnings
	@cd sdk && npm run lint

# Format code
fmt:
	@echo "🎨 Formatting code..."
	@cargo fmt --all
	@cd sdk && npm run lint -- --fix

# Deploy to mainnet
deploy-mainnet:
	@echo "🚀 Deploying to mainnet..."
	@echo "⚠️  This will deploy to mainnet - are you sure?"
	@read -p "Continue? (y/N): " confirm && [ "$$confirm" = "y" ]
	@cd solana-program && anchor deploy --provider.cluster mainnet
	@docker build -t guardian:latest guardian/
	@echo "✅ Mainnet deployment complete"

# Development setup
dev-setup:
	@echo "🔧 Setting up development environment..."
	@type solana > /dev/null || echo "❌ Install Solana CLI"
	@type anchor > /dev/null || echo "❌ Install Anchor CLI"  
	@type docker > /dev/null || echo "❌ Install Docker"
	@type node > /dev/null || echo "❌ Install Node.js"
	@./scripts/build.sh
	@echo "✅ Development setup complete"

# Quick demo
quick-demo:
	@echo "🎭 Running quick demo..."
	@./scripts/devnet_demo.sh --demo-only

# Install dependencies
install:
	@echo "📦 Installing dependencies..."
	@cargo fetch
	@cd sdk && npm install

# Watch for changes
watch:
	@echo "👀 Watching for changes..."
	@cd solana-program && cargo watch -x "build"

# Help
help:
	@echo "Available commands:"
	@echo "  build         Build all components"
	@echo "  build-rust    Build only Rust components"
	@echo "  build-ts      Build only TypeScript SDK"
	@echo "  test          Run all tests"
	@echo "  devnet-up     Start devnet environment"
	@echo "  devnet-down   Stop devnet environment"
	@echo "  clean         Clean all build artifacts"
	@echo "  lint          Run linting on all code"
	@echo "  fmt           Format all code"
	@echo "  deploy-mainnet Deploy to mainnet (⚠️ use carefully)"
	@echo "  dev-setup     Setup development environment"
	@echo "  quick-demo    Run quick demo"
	@echo "  install       Install all dependencies"
	@echo "  watch         Watch for file changes"
	@echo "  help          Show this help message"