# Database Setup Guide for Beginners

This guide will help you set up PostgreSQL database for the GoQuant Position System, even if you have zero knowledge about databases.

## What is a Database?

A database is like a digital filing cabinet that stores all your application's data (positions, trades, user information, etc.) in an organized way.

---

## Option 1: Using Docker (Easiest - Recommended)

Docker is like a mini-computer inside your computer that runs the database. This is the easiest option!

### Step 1: Install Docker

**Windows:**
1. Download Docker Desktop from: https://www.docker.com/products/docker-desktop
2. Run the installer
3. Restart your computer
4. Open Docker Desktop (it should start automatically)

**Mac:**
1. Download Docker Desktop from: https://www.docker.com/products/docker-desktop
2. Drag Docker to Applications folder
3. Open Docker Desktop

**Linux:**
```bash
# Ubuntu/Debian
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh
sudo usermod -aG docker $USER
# Log out and log back in
```

### Step 2: Start the Database

Open a terminal/command prompt in the `goquant-position-system` folder and run:

```bash
docker-compose up -d
```

That's it! Your database is now running. 🎉

### Step 3: Verify It's Working

```bash
docker ps
```

You should see a container named `goquant-postgres` running.

### Common Docker Commands

```bash
# Stop the database
docker-compose down

# Start the database
docker-compose up -d

# View database logs
docker-compose logs postgres

# Restart the database
docker-compose restart postgres

# Delete everything and start fresh
docker-compose down -v
docker-compose up -d
```

---

## Option 2: Installing PostgreSQL Directly

If you don't want to use Docker, you can install PostgreSQL directly on your computer.

### Windows

1. Download PostgreSQL from: https://www.postgresql.org/download/windows/
2. Run the installer
3. During installation:
   - Remember the password you set for the "postgres" user
   - Keep the default port: 5432
   - Don't change other settings unless you know what you're doing

4. After installation, open "pgAdmin" (comes with PostgreSQL)

5. Create a new database:
   - Right-click on "Databases"
   - Click "Create" → "Database"
   - Name: `goquant_positions`
   - Click "Save"

6. Create a user:
   - Open "Query Tool" (click the database icon)
   - Run this command:
   ```sql
   CREATE USER goquant WITH PASSWORD 'your_password_here';
   GRANT ALL PRIVILEGES ON DATABASE goquant_positions TO goquant;
   ```

### Mac

```bash
# Install using Homebrew
brew install postgresql@15

# Start PostgreSQL
brew services start postgresql@15

# Create database and user
psql postgres
CREATE DATABASE goquant_positions;
CREATE USER goquant WITH PASSWORD 'your_password_here';
GRANT ALL PRIVILEGES ON DATABASE goquant_positions TO goquant;
\q
```

### Linux (Ubuntu/Debian)

```bash
# Install PostgreSQL
sudo apt update
sudo apt install postgresql postgresql-contrib

# Start PostgreSQL
sudo systemctl start postgresql
sudo systemctl enable postgresql

# Create database and user
sudo -u postgres psql
CREATE DATABASE goquant_positions;
CREATE USER goquant WITH PASSWORD 'your_password_here';
GRANT ALL PRIVILEGES ON DATABASE goquant_positions TO goquant;
\q
```

---

## Step 4: Update Configuration File

1. Open the file: `config/local.toml.example`
2. Copy it and rename to: `config/local.toml`
3. Edit `config/local.toml` and update the database URL:

**If using Docker (Option 1):**
```toml
[database]
url = "postgres://goquant:goquant_password@localhost:5432/goquant_positions"
```

**If installed directly (Option 2):**
```toml
[database]
url = "postgres://goquant:your_password_here@localhost:5432/goquant_positions"
```

Replace `your_password_here` with the password you set during installation.

---

## Step 5: Run Database Migrations

Migrations create all the tables and structure needed by the application.

### Method 1: Using the provided script (Windows - WSL required)

```bash
# In Windows, use WSL (Windows Subsystem for Linux)
wsl
cd /mnt/c/Users/darsh/Downloads/pos-man-assess/goquant-position-system
chmod +x scripts/setup.sh
./scripts/setup.sh
```

### Method 2: Manual setup

```bash
# Navigate to backend folder
cd backend

# Install sqlx-cli (one-time setup)
cargo install sqlx-cli --no-default-features --features postgres

# Set database URL (Windows Command Prompt)
set DATABASE_URL=postgres://goquant:goquant_password@localhost:5432/goquant_positions

# Set database URL (Windows PowerShell)
$env:DATABASE_URL="postgres://goquant:goquant_password@localhost:5432/goquant_positions"

# Set database URL (Mac/Linux)
export DATABASE_URL="postgres://goquant:goquant_password@localhost:5432/goquant_positions"

# Create database (if not exists)
sqlx database create

# Run migrations
sqlx migrate run --source ../migrations
```

---

## Step 6: Test the Connection

Create a simple test file to verify everything works:

**Create `test-db.bat` (Windows):**
```batch
@echo off
set DATABASE_URL=postgres://goquant:goquant_password@localhost:5432/goquant_positions
cd backend
cargo build
echo Database connection test complete!
pause
```

**Create `test-db.sh` (Mac/Linux):**
```bash
#!/bin/bash
export DATABASE_URL="postgres://goquant:goquant_password@localhost:5432/goquant_positions"
cd backend
cargo build
echo "Database connection test complete!"
```

Run it:
```bash
# Windows
test-db.bat

# Mac/Linux
chmod +x test-db.sh
./test-db.sh
```

If it builds successfully, your database is connected! 🎉

---

## Troubleshooting

### Error: "Connection refused"

**Solution:**
- Make sure PostgreSQL is running
- For Docker: Run `docker-compose up -d`
- For direct install: Check if PostgreSQL service is running

### Error: "Password authentication failed"

**Solution:**
- Check that your password in `config/local.toml` matches what you set
- Make sure you're using the correct username (should be `goquant`)

### Error: "Database does not exist"

**Solution:**
```bash
# Set DATABASE_URL first (see Step 5)
sqlx database create
```

### Error: "Port 5432 already in use"

**Solution:**
- Another PostgreSQL instance is running
- Stop other PostgreSQL instances or change the port in `docker-compose.yml`

### How to view database data?

**Using Docker:**
```bash
# Connect to database
docker exec -it goquant-postgres psql -U goquant -d goquant_positions

# List all tables
\dt

# View data from positions table
SELECT * FROM positions;

# Exit
\q
```

**Using pgAdmin (GUI):**
1. Open pgAdmin
2. Add new server
3. Enter connection details:
   - Host: localhost
   - Port: 5432
   - Database: goquant_positions
   - Username: goquant
   - Password: goquant_password (or your password)

---

## Quick Reference

### Database URL Format
```
postgres://USERNAME:PASSWORD@HOST:PORT/DATABASE_NAME
```

Example:
```
postgres://goquant:goquant_password@localhost:5432/goquant_positions
```

### Important Files
- `config/local.toml` - Your database connection settings
- `migrations/*.sql` - Database structure definitions
- `docker-compose.yml` - Docker container configuration

### Common Tasks

**Start database (Docker):**
```bash
docker-compose up -d
```

**Stop database (Docker):**
```bash
docker-compose down
```

**View database logs:**
```bash
docker-compose logs -f postgres
```

**Reset database (delete all data):**
```bash
docker-compose down -v
docker-compose up -d
cd backend
sqlx migrate run --source ../migrations
```

**Backup database:**
```bash
# Docker
docker exec goquant-postgres pg_dump -U goquant goquant_positions > backup.sql

# Direct install
pg_dump -U goquant goquant_positions > backup.sql
```

**Restore from backup:**
```bash
# Docker
docker exec -i goquant-postgres psql -U goquant goquant_positions < backup.sql

# Direct install
psql -U goquant goquant_positions < backup.sql
```

---

## Next Steps

After your database is set up and running:

1. ✅ Database is running (Docker or direct install)
2. ✅ Configuration file updated (`config/local.toml`)
3. ✅ Migrations run successfully
4. 🚀 Ready to run the application!

To start the backend:
```bash
cd backend
cargo run
```

The API will be available at:
- HTTP API: http://localhost:8080
- WebSocket: ws://localhost:9090

---

## Need Help?

If you're still having issues:

1. Check Docker is running: `docker ps`
2. Check database logs: `docker-compose logs postgres`
3. Verify config file: `cat config/local.toml`
4. Test database connection manually (see "Test the Connection" section)

Remember: The database is just a storage system. Once it's running, you don't need to interact with it directly - the backend application handles everything!
