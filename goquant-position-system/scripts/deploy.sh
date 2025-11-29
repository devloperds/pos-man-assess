#!/bin/bash

# GoQuant Position System Deployment Script

set -e

echo "===================================="
echo "GoQuant Position System Deployment"
echo "===================================="

# Check if anchor is available
if ! command -v anchor &> /dev/null; then
    echo "Error: Anchor CLI is not installed"
    exit 1
fi

# Check if solana is available
if ! command -v solana &> /dev/null; then
    echo "Error: Solana CLI is not installed"
    exit 1
fi

# Get deployment environment
ENVIRONMENT=${1:-localnet}

echo "Deploying to: $ENVIRONMENT"

# Configure Solana CLI
case $ENVIRONMENT in
    localnet)
        solana config set --url http://localhost:8899
        ;;
    devnet)
        solana config set --url https://api.devnet.solana.com
        ;;
    mainnet)
        solana config set --url https://api.mainnet-beta.solana.com
        ;;
    *)
        echo "Error: Invalid environment. Use: localnet, devnet, or mainnet"
        exit 1
        ;;
esac

# Check wallet balance
BALANCE=$(solana balance)
echo "Wallet balance: $BALANCE"

if [ "$ENVIRONMENT" = "localnet" ]; then
    echo "Airdropping SOL for localnet deployment..."
    solana airdrop 2 || echo "Airdrop failed, continuing anyway..."
fi

echo ""
echo "Building Anchor program..."
anchor build

echo ""
echo "Deploying Anchor program..."
anchor deploy

echo ""
echo "Deployment successful!"
echo ""
echo "Program ID can be found in target/deploy/position_program-keypair.json"
echo ""
echo "Next steps:"
echo "1. Update config files with the new program ID"
echo "2. Start the backend service"
echo "3. Run tests with './scripts/test.sh'"
echo ""
