#!/bin/bash
set -e

echo "🎭 FHE Swap Devnet Demo"
echo "======================"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Check prerequisites
check_prerequisites() {
    echo -e "${BLUE}Checking prerequisites...${NC}"
    
    commands=("solana" "anchor" "docker")
    for cmd in "${commands[@]}"; do
        if ! command -v "$cmd" &> /dev/null; then
            echo -e "${RED}❌ $cmd is not installed${NC}"
            exit 1
        fi
    done
    
    echo -e "${GREEN}✅ All prerequisites installed${NC}"
}

# Setup devnet environment
setup_devnet() {
    echo -e "${YELLOW}Setting up devnet environment...${NC}"
    
    # Build everything
    ./scripts/build.sh
    
    # Check if devnet is already running
    if docker-compose ps | grep -q "Up"; then
        echo -e "${BLUE}🟡 Devnet environment already running${NC}"
    else
        echo -e "${BLUE}🚀 Starting devnet environment...${NC}"
        ./scripts/devnet_validator.sh
    fi
}

# Run SDK demo
run_sdk_demo() {
    echo -e "${YELLOW}Running SDK demo...${NC}"
    
    # Check if SDK is built
    if [[ ! -f sdk/dist/index.js ]]; then
        echo -e "${RED}❌ SDK not built. Run './scripts/build.sh' first${NC}"
        exit 1
    fi
    
    # Run node demo
    cd sdk
    npm install
    npx ts-node examples/node-demo.ts
    cd ..
}

# Print help
print_help() {
    echo "Usage: $0 [OPTIONS]"
    echo "  --full          Run full setup and demo"
    echo "  --demo-only     Run only the SDK demo"
    echo "  --setup-only    Setup environment only"
    echo "  --help          Show this help"
}

# Main execution
main() {
    case "${1:-full}" in
        "--full")
            check_prerequisites
            setup_devnet
            # Wait for services to be ready
            echo -e "${BLUE}⏳ Waiting for services...${NC}"
            sleep 10
            run_sdk_demo
            ;;
        "--demo-only")
            run_sdk_demo
            ;;
        "--setup-only")
            check_prerequisites
            setup_devnet
            ;;
        "--help")
            print_help
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            print_help
            exit 1
            ;;
    esac
    
    echo -e "${GREEN}🎉 Demo completed successfully!${NC}"
}

main "$@"