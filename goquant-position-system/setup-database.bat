@echo off
echo ========================================
echo GoQuant Database Quick Setup (Windows)
echo ========================================
echo.

REM Check if Docker is running
docker ps >nul 2>&1
if %errorlevel% neq 0 (
    echo ERROR: Docker is not running!
    echo Please start Docker Desktop and try again.
    echo.
    echo Download Docker from: https://www.docker.com/products/docker-desktop
    pause
    exit /b 1
)

echo [1/4] Starting PostgreSQL database with Docker...
docker-compose up -d

echo.
echo [2/4] Waiting for database to be ready...
timeout /t 5 /nobreak >nul

echo.
echo [3/4] Checking if config file exists...
if not exist "config\local.toml" (
    echo Creating config\local.toml from example...
    copy "config\local.toml.example" "config\local.toml"
    echo Config file created! Using default settings.
) else (
    echo Config file already exists.
)

echo.
echo [4/4] Setting up database schema...
cd backend

REM Set database URL
set DATABASE_URL=postgres://goquant:goquant_password@localhost:5432/goquant_positions

REM Check if sqlx-cli is installed
sqlx --version >nul 2>&1
if %errorlevel% neq 0 (
    echo Installing sqlx-cli (this may take a few minutes, one-time only)...
    cargo install sqlx-cli --no-default-features --features postgres
)

echo Creating database...
sqlx database create 2>nul

echo Running migrations...
sqlx migrate run --source ..\migrations

cd ..

echo.
echo ========================================
echo Database Setup Complete! 🎉
echo ========================================
echo.
echo Database is running on: localhost:5432
echo Database name: goquant_positions
echo Username: goquant
echo Password: goquant_password
echo.
echo To start the backend server, run:
echo   cd backend
echo   cargo run
echo.
echo To stop the database, run:
echo   docker-compose down
echo.
pause
