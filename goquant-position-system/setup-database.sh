#!/bin/bash

echo "========================================"
echo "GoQuant Database Quick Setup (Mac/Linux)"
echo "========================================"
echo ""

# Check if Docker is running
if ! docker ps &> /dev/null; then
    echo "ERROR: Docker is not running!"
    echo "Please start Docker and try again."
    echo ""
    echo "Download Docker from: https://www.docker.com/products/docker-desktop"
    exit 1
fi

echo "[1/4] Starting PostgreSQL database with Docker..."
docker-compose up -d

echo ""
echo "[2/4] Waiting for database to be ready..."
sleep 5

echo ""
echo "[3/4] Checking if config file exists..."
if [ ! -f "config/local.toml" ]; then
    echo "Creating config/local.toml from example..."
    cp "config/local.toml.example" "config/local.toml"
    echo "Config file created! Using default settings."
else
    echo "Config file already exists."
fi

echo ""
echo "[4/4] Setting up database schema..."
cd backend

# Set database URL
export DATABASE_URL="postgres://goquant:goquant_password@localhost:5432/goquant_positions"

# Check if sqlx-cli is installed
if ! command -v sqlx &> /dev/null; then
    echo "Installing sqlx-cli (this may take a few minutes, one-time only)..."
    cargo install sqlx-cli --no-default-features --features postgres
fi

echo "Creating database..."
sqlx database create 2>/dev/null || true

echo "Running migrations..."
sqlx migrate run --source ../migrations

cd ..

echo ""
echo "========================================"
echo "Database Setup Complete! 🎉"
echo "========================================"
echo ""
echo "Database is running on: localhost:5432"
echo "Database name: goquant_positions"
echo "Username: goquant"
echo "Password: goquant_password"
echo ""
echo "To start the backend server, run:"
echo "  cd backend"
echo "  cargo run"
echo ""
echo "To stop the database, run:"
echo "  docker-compose down"
echo ""
