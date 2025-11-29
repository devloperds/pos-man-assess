@echo off
echo ========================================
echo Starting GoQuant Position System
echo ========================================
echo.

REM Check if Docker is running
docker ps >nul 2>&1
if %errorlevel% neq 0 (
    echo ERROR: Docker is not running!
    echo Starting Docker Desktop...
    start "" "C:\Program Files\Docker\Docker\Docker Desktop.exe"
    echo Waiting for Docker to start (30 seconds)...
    timeout /t 30 /nobreak >nul
)

REM Check if database is running
docker ps | findstr goquant-postgres >nul 2>&1
if %errorlevel% neq 0 (
    echo Database is not running. Starting database...
    docker-compose up -d
    echo Waiting for database to be ready...
    timeout /t 5 /nobreak >nul
) else (
    echo Database is already running.
)

REM Check if config exists
if not exist "config\local.toml" (
    echo Config file not found! Creating from example...
    copy "config\local.toml.example" "config\local.toml"
)

echo.
echo Starting backend server...
echo.
echo API will be available at: http://localhost:8080
echo WebSocket will be available at: ws://localhost:9090
echo.
echo Press Ctrl+C to stop the server
echo.

cd backend
set CONFIG_PATH=..\config\local.toml
set RUST_LOG=info
cargo run

pause
