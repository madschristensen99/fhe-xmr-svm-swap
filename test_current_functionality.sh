#!/bin/bash
echo "🔍 Testing Current Functionality"
echo "================================="

# Test TypeScript SDK
echo "1. TypeScript SDK:"
cd sdk
if npm run build > /dev/null 2>&1; then
    echo "   ✅ SDK compiles successfully"
else
    echo "   ❌ SDK failed to compile"
    exit 1
fi

# Test Rust Guardian
echo "2. Guardian Bot:"
cd ../guardian
if cargo check > /dev/null 2>&1; then
    echo "   ✅ Guardian compiles successfully"
else
    echo "   ❌ Guardian failed to compile"
    exit 1
fi

# Test Rust Solana Program structure
echo "3. Solana Program Structure:"
cd ../solana-program
if cargo check > /dev/null 2>&1; then
    echo "   ✅ Program structure is valid"
    echo "   ⚠️  Requires anchor build for BPF compilation"
else
    echo "   ❌ Program structure issues"
    exit 1
fi

cd ..

echo ""
echo "✅ Current Status:"
echo "=================="
echo "✅ TypeScript SDK: Ready for use (compiles)"
echo "✅ Guardian: Ready for use (compiles)"  
echo "✅ Solana Program: Structure ready (needs anchor build)"
echo ""
echo "🔧 What you can do right now:"
echo "============================="
echo "1. npm install && npm run dev (in sdk/)"
echo "2. cargo run --release (in guardian/)"
echo "3. cd solana-program && anchor build"
echo "4. Use the SDK in browser with basic functionality"