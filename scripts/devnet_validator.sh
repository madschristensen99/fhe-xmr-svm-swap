#!/bin/bash
set -e

echo "🐳 Starting Devnet Environment"
echo "=============================="

# Check if Docker is running
if ! docker info > /dev/null 2>&1; then
    echo "❌ Docker is not running. Please start Docker first."
    exit 1
fi

# Check if .env exists, create from example if not
if [[ ! -f .env ]]; then
    echo "📋 Creating .env from .env.example"
    cp .env.example .env
fi

# Create Docker Compose file if it doesn't exist
if [[ ! -f docker-compose.yml ]]; then
    cat > docker-compose.yml << EOF
version: '3.8'

services:
  solana-validator:
    image: solanalabs/solana:v1.16.19
    ports:
      - "8899:8899"
      - "8900:8900"
    command: |
      solana-test-validator
      --reset
      --rpc-port 8899
      --log
      --bpf-program Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS ./solana-program/target/deploy/fhe_swap.so
      --account-dir ./test-ledger
    volumes:
      - ./test-ledger:/solana/test-ledger
      - ./solana-program/target/deploy:/solana/target/deploy
    network_mode: host

  guardian:
    build: 
      context: .
      dockerfile: guardian/Dockerfile
    depends_on:
      - solana-validator
    environment:
      - SOLANA_RPC_URL=http://localhost:8899
      - COPROCESSOR_URL=http://localhost:8080
    env_file:
      - .env
    restart: unless-stopped
EOF
fi

echo "🚀 Starting services..."
docker-compose up --build