#!/bin/bash

echo "========================================"
echo "Starting GoQuant Position System"
echo "========================================"
echo ""

# Check if Docker is running
if ! docker ps &> /dev/null; then
    echo "ERROR: Docker is not running!"
    echo "Please start Docker and try again."
    exit 1
fi

# Check if database is running
if ! docker ps | grep -q goquant-postgres; then
    echo "Database is not running. Starting database..."
    docker-compose up -d
    echo "Waiting for database to be ready..."
    sleep 5
else
    echo "Database is already running."
fi

# Check if config exists
if [ ! -f "config/local.toml" ]; then
    echo "Config file not found! Creating from example..."
    cp "config/local.toml.example" "config/local.toml"
fi

echo ""
echo "Starting backend server..."
echo ""
echo "API will be available at: http://localhost:8080"
echo "WebSocket will be available at: ws://localhost:9090"
echo ""
echo "Press Ctrl+C to stop the server"
echo ""

cd backend
export CONFIG_PATH="../config/local.toml"
export RUST_LOG=info
cargo run
