#!/bin/bash
set -e

echo "🚀 FHE Swap Build Script"
echo "========================"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Build Rust components
echo -e "${YELLOW}Building Rust programs...${NC}"
cd solana-program
anchor build
echo -e "${GREEN}✅ Solana program built successfully${NC}"

cd ../guardian
echo -e "${YELLOW}Building guardian...${NC}"
cargo build --release
echo -e "${GREEN}✅ Guardian built successfully${NC}"

# Build TypeScript SDK
cd ../sdk
echo -e "${YELLOW}Building TypeScript SDK...${NC}"
npm install
npm run build
echo -e "${GREEN}✅ TypeScript SDK built successfully${NC}"

echo -e "${GREEN}🎉 All components built successfully!${NC}"