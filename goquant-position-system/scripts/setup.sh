#!/bin/bash

# GoQuant Position System Setup Script

set -e

echo "===================================="
echo "GoQuant Position System Setup"
echo "===================================="

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "Error: Rust is not installed. Please install Rust from https://rustup.rs/"
    exit 1
fi

# Check if Solana CLI is installed
if ! command -v solana &> /dev/null; then
    echo "Error: Solana CLI is not installed. Please install from https://docs.solana.com/cli/install-solana-cli-tools"
    exit 1
fi

# Check if Anchor is installed
if ! command -v anchor &> /dev/null; then
    echo "Error: Anchor is not installed. Please install from https://www.anchor-lang.com/docs/installation"
    exit 1
fi

# Check if PostgreSQL is installed
if ! command -v psql &> /dev/null; then
    echo "Warning: PostgreSQL CLI not found. Make sure PostgreSQL is installed and running."
fi

# Check if Docker is installed (optional)
if command -v docker &> /dev/null; then
    echo "✓ Docker is installed"
    DOCKER_AVAILABLE=true
else
    echo "Warning: Docker is not installed. You'll need to set up PostgreSQL manually."
    DOCKER_AVAILABLE=false
fi

echo ""
echo "Creating configuration files..."

# Create local config from example
if [ ! -f config/local.toml ]; then
    cp config/local.toml.example config/local.toml
    echo "✓ Created config/local.toml"
else
    echo "✓ config/local.toml already exists"
fi

echo ""
echo "Installing dependencies..."

# Install backend dependencies
echo "Installing Rust backend dependencies..."
cd backend
cargo build
cd ..

echo ""
echo "Setting up database..."

if [ "$DOCKER_AVAILABLE" = true ]; then
    echo "Starting PostgreSQL with Docker Compose..."
    docker-compose up -d postgres
    
    echo "Waiting for PostgreSQL to be ready..."
    sleep 5
    
    echo "✓ Database is running"
else
    echo "Please ensure PostgreSQL is running and create a database named 'goquant_positions'"
    echo "Example: createdb goquant_positions"
fi

echo ""
echo "Running database migrations..."
cd backend
sqlx database create || echo "Database already exists"
sqlx migrate run
cd ..

echo ""
echo "Building Solana program..."
anchor build

echo ""
echo "===================================="
echo "Setup Complete!"
echo "===================================="
echo ""
echo "Next steps:"
echo "1. Update config/local.toml with your settings"
echo "2. Run './scripts/deploy.sh' to deploy the Solana program"
echo "3. Run 'cargo run' from the backend directory to start the server"
echo ""
