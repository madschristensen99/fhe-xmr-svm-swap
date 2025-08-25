#!/bin/bash

# Configuration
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" &> /dev/null && pwd )"
ROOT_DIR="$( cd "$SCRIPT_DIR/.." &> /dev/null && pwd )"

# Default values
ENV_FILE="$ROOT_DIR/.env"
CARGO_FEATURES=""

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --env)
            ENV_FILE="$2"
            shift 2
            ;;
        --features)
            CARGO_FEATURES="--features $2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo "  --env FILE      Use specified .env file (default: .env)"
            echo "  --features F    Build with specified cargo features"
            echo "  --help          Show this help message"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Check if .env exists, use example if not
if [[ ! -f "$ENV_FILE" ]]; then
    echo "⚠️  .env file not found at $ENV_FILE, copying from .env.example"
    cp "$ROOT_DIR/.env.example" "$ENV_FILE"
fi

# Source environment variables
source "$ENV_FILE"

# Change to guardian directory& echo "🔧 Building guardian..."
cd "$ROOT_DIR/guardian"

# Build the guardian
echo "🔨 Building guardian binary..."
cargo build --release $CARGO_FEATURES

# Check build success
if [[ $? -ne 0 ]]; then
    echo "❌ Guardian build failed"
    exit 1
fi

echo "✅ Guardian built successfully"
echo "🎮 Starting guardian service..."

# Run the guardian
RUST_LOG=info cargo run --release $CARGO_FEATURES