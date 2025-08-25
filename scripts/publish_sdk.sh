#!/bin/bash
set -e

echo "📦 Publishing FHE Swap SDK"
echo "============================"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Variables
NPM_REGISTRY="npm"
PACKAGE_NAME="@fhe-swap/sdk"
VERSION=$(cd sdk && node -p "require('./package.json').version")

# Check if logged in to npm
if ! npm whoami > /dev/null 2>&1; then
    echo -e "${RED}❌ Not logged in to npm${NC}"
    echo -e "${BLUE}Run 'npm login' first${NC}"
    exit 1
fi

# Build SDK
echo -e "${YELLOW}Building SDK...${NC}"
cd sdk
npm install
npm run build

# Dry run
echo -e "${YELLOW}Dry run package...${NC}"
npm pack --dry-run

# Confirm publishing
echo -e "${BLUE}Ready to publish version $VERSION to $NPM_REGISTRY${NC}"
read -p "Continue with publishing? (y/N) " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo -e "${YELLOW}Publishing cancelled${NC}"
    exit 0
fi

# Publish
echo -e "${BLUE}Publishing...${NC}"
npm publish --registry https://registry.npmjs.org/

echo -e "${GREEN}✅ SDK published successfully!${NC}"
echo -e "${GREEN}Package: $PACKAGE_NAME v$VERSION${NC}"