# Quick Start Guide - Database Setup

Since you have zero knowledge of databases, here's the **simplest** way to get started:

## Super Simple 3-Step Setup

### Step 1: Install Docker
Docker will run your database for you - no complicated setup needed!

**Download Docker Desktop:**
- Windows/Mac: https://www.docker.com/products/docker-desktop
- Install it and start Docker Desktop

### Step 2: Run the Setup Script

Open a command prompt (Windows) or terminal (Mac/Linux) in this folder and run:

**Windows:**
```cmd
setup-database.bat
```

**Mac/Linux:**
```bash
chmod +x setup-database.sh
./setup-database.sh
```

This script will:
- ✅ Start the database
- ✅ Create all necessary tables
- ✅ Configure everything automatically

### Step 3: Start the Application

**Windows:**
```cmd
start.bat
```

**Mac/Linux:**
```bash
chmod +x start.sh
./start.sh
```

That's it! Your database is running and connected! 🎉

---

## What Just Happened?

1. **Docker** created a mini-computer inside your computer running PostgreSQL (the database software)
2. **Setup script** created the database structure (tables for positions, trades, etc.)
3. **Start script** connected your backend application to the database

---

## Useful Commands

**Check if database is running:**
```cmd
docker ps
```
You should see `goquant-postgres` in the list.

**Stop everything:**
```cmd
docker-compose down
```

**Start database again:**
```cmd
docker-compose up -d
```

**View what's in the database:**
```cmd
docker exec -it goquant-postgres psql -U goquant -d goquant_positions
```
Then type `\dt` to see tables, or `SELECT * FROM positions;` to see positions.
Type `\q` to exit.

**Delete everything and start fresh:**
```cmd
docker-compose down -v
setup-database.bat
```

---

## Troubleshooting

**"Docker is not running"**
- Start Docker Desktop application
- Wait for it to fully start (whale icon should be steady, not animated)

**"Port 5432 already in use"**
- Another database is running on your computer
- Either stop it, or edit `docker-compose.yml` and change `5432:5432` to `5433:5432`

**"Permission denied" (Mac/Linux)**
- Run: `chmod +x setup-database.sh start.sh`

---

## What's a Database Anyway?

Think of it like Excel spreadsheets, but:
- ✅ Faster for large amounts of data
- ✅ Multiple programs can use it at once
- ✅ Built for storing and finding data quickly
- ✅ More reliable (data won't get corrupted easily)

Your application stores:
- **Positions** - Active trading positions
- **Trades** - Historical closed trades
- **Liquidations** - When positions were liquidated
- **Price History** - Historical price data
- **User Stats** - Statistics for each user

---

## Need More Details?

Read the full guide in `DATABASE_SETUP.md` for:
- Detailed explanations
- Alternative installation methods
- Advanced configuration
- Backup and restore procedures

---

## Summary

✅ **Install Docker** → ✅ **Run `setup-database.bat`** → ✅ **Run `start.bat`** → 🎉 **Done!**

The database runs in the background. You don't need to do anything with it - the application handles everything automatically!
