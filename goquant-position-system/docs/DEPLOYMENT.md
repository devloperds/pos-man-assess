# Deployment Guide

## Prerequisites

### Required Tools
- Rust (1.70+)
- Solana CLI (1.18+)
- Anchor CLI (0.32+)
- PostgreSQL (15+)
- Docker & Docker Compose (optional)
- Node.js (18+) - for testing

### Installation

#### Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update
```

#### Solana CLI
```bash
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
```

#### Anchor
```bash
cargo install --git https://github.com/coral-xyz/anchor --tag v0.32.1 anchor-cli
```

#### PostgreSQL
```bash
# Ubuntu/Debian
sudo apt-get install postgresql postgresql-contrib

# macOS
brew install postgresql@15

# Or use Docker (recommended)
docker pull postgres:15-alpine
```

---

## Quick Start with Docker

The easiest way to get started is using Docker Compose:

```bash
# Clone the repository
cd goquant-position-system

# Start all services
docker-compose up -d

# Check status
docker-compose ps

# View logs
docker-compose logs -f
```

This will start:
- PostgreSQL database on port 5432
- Backend API server on port 8080
- WebSocket server on port 9090

---

## Manual Deployment

### 1. Database Setup

#### Using Docker
```bash
docker run -d \
  --name goquant-postgres \
  -e POSTGRES_DB=goquant_positions \
  -e POSTGRES_USER=goquant \
  -e POSTGRES_PASSWORD=your_password \
  -p 5432:5432 \
  postgres:15-alpine
```

#### Manual PostgreSQL Setup
```bash
# Create database
createdb goquant_positions

# Create user
psql -c "CREATE USER goquant WITH PASSWORD 'your_password';"
psql -c "GRANT ALL PRIVILEGES ON DATABASE goquant_positions TO goquant;"
```

#### Run Migrations
```bash
cd backend
export DATABASE_URL="postgres://goquant:your_password@localhost:5432/goquant_positions"
sqlx database create
sqlx migrate run
```

### 2. Configure Environment

Create or modify `config/local.toml`:

```toml
[server]
host = "0.0.0.0"
port = 8080
websocket_port = 9090

[database]
url = "postgres://goquant:your_password@localhost:5432/goquant_positions"
max_connections = 10
min_connections = 2

[solana]
rpc_url = "https://api.mainnet-beta.solana.com"
ws_url = "wss://api.mainnet-beta.solana.com"
commitment = "confirmed"

[position]
max_leverage = 20
min_margin_ratio = 0.05
liquidation_threshold = 0.03
maintenance_margin = 0.04

[monitoring]
update_interval_ms = 1000
price_feed_interval_ms = 500

[logging]
level = "info"
format = "json"
```

### 3. Deploy Solana Program

#### For Localnet (Development)
```bash
# Start local validator
solana-test-validator

# In another terminal
cd goquant-position-system

# Configure for localnet
solana config set --url http://localhost:8899

# Airdrop SOL
solana airdrop 2

# Build and deploy
anchor build
anchor deploy

# Note the program ID from deployment
```

#### For Devnet
```bash
# Configure for devnet
solana config set --url https://api.devnet.solana.com

# Request airdrop
solana airdrop 2

# Build and deploy
anchor build
anchor deploy
```

#### For Mainnet
```bash
# Configure for mainnet
solana config set --url https://api.mainnet-beta.solana.com

# Ensure you have enough SOL for deployment (~5 SOL)
solana balance

# Build and deploy
anchor build
anchor deploy

# IMPORTANT: Save the program ID and update configs
```

### 4. Build Backend

```bash
cd backend

# Build in release mode
cargo build --release

# The binary will be in target/release/goquant-backend
```

### 5. Start Backend Service

```bash
# Set environment variables
export CONFIG_PATH="../config/local.toml"
export RUST_LOG=info

# Run the service
cargo run --release

# Or use the built binary
./target/release/goquant-backend
```

---

## Production Deployment

### Using systemd (Linux)

Create `/etc/systemd/system/goquant-backend.service`:

```ini
[Unit]
Description=GoQuant Position System Backend
After=network.target postgresql.service

[Service]
Type=simple
User=goquant
WorkingDirectory=/opt/goquant-position-system/backend
Environment="CONFIG_PATH=/opt/goquant-position-system/config/production.toml"
Environment="RUST_LOG=info"
ExecStart=/opt/goquant-position-system/backend/target/release/goquant-backend
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Enable and start:
```bash
sudo systemctl enable goquant-backend
sudo systemctl start goquant-backend
sudo systemctl status goquant-backend
```

### Using Docker in Production

```bash
# Build production image
docker build -t goquant-backend:latest ./backend

# Run container
docker run -d \
  --name goquant-backend \
  -p 8080:8080 \
  -p 9090:9090 \
  -v /path/to/config:/app/config \
  -e CONFIG_PATH=/app/config/production.toml \
  -e RUST_LOG=info \
  --restart unless-stopped \
  goquant-backend:latest
```

### Kubernetes Deployment

Example deployment manifest:

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: goquant-backend
spec:
  replicas: 3
  selector:
    matchLabels:
      app: goquant-backend
  template:
    metadata:
      labels:
        app: goquant-backend
    spec:
      containers:
      - name: backend
        image: goquant-backend:latest
        ports:
        - containerPort: 8080
        - containerPort: 9090
        env:
        - name: CONFIG_PATH
          value: "/app/config/production.toml"
        - name: RUST_LOG
          value: "info"
        volumeMounts:
        - name: config
          mountPath: /app/config
      volumes:
      - name: config
        configMap:
          name: goquant-config
---
apiVersion: v1
kind: Service
metadata:
  name: goquant-backend
spec:
  selector:
    app: goquant-backend
  ports:
  - name: http
    port: 8080
    targetPort: 8080
  - name: websocket
    port: 9090
    targetPort: 9090
  type: LoadBalancer
```

---

## Configuration for Different Environments

### Development (Localnet)
- Use local Solana validator
- Local PostgreSQL
- Debug logging
- Lower leverage limits
- Frequent monitoring intervals

### Staging (Devnet)
- Solana Devnet
- Staging database
- Info logging
- Production-like settings
- Test with real blockchain latency

### Production (Mainnet)
- Solana Mainnet
- Production database with replication
- Structured JSON logging
- Maximum leverage: 20x
- Optimized monitoring intervals
- Enable all security features
- Set up monitoring and alerts

---

## Monitoring & Maintenance

### Health Checks
```bash
# API health
curl http://localhost:8080/health

# Database connectivity
psql -h localhost -U goquant -d goquant_positions -c "SELECT 1;"

# Solana connectivity
solana cluster-version
```

### Logs
```bash
# Using systemd
journalctl -u goquant-backend -f

# Using Docker
docker logs -f goquant-backend

# Direct file logs (if configured)
tail -f /var/log/goquant/backend.log
```

### Database Backups
```bash
# Backup
pg_dump -h localhost -U goquant goquant_positions > backup_$(date +%Y%m%d).sql

# Restore
psql -h localhost -U goquant goquant_positions < backup_20240101.sql
```

---

## Troubleshooting

### Database Connection Issues
```bash
# Check PostgreSQL is running
systemctl status postgresql

# Test connection
psql -h localhost -U goquant -d goquant_positions

# Check connection string in config
```

### Solana RPC Issues
```bash
# Test RPC connection
solana cluster-version --url https://api.mainnet-beta.solana.com

# Check program deployment
solana program show <PROGRAM_ID>
```

### Port Already in Use
```bash
# Find process using port
lsof -i :8080

# Kill process if needed
kill -9 <PID>
```

### Migration Failures
```bash
# Check migration status
sqlx migrate info

# Revert last migration
sqlx migrate revert

# Force migration
sqlx migrate run --force
```

---

## Security Checklist

- [ ] Change all default passwords
- [ ] Use environment variables for secrets
- [ ] Enable SSL/TLS for database connections
- [ ] Use WSS for WebSocket in production
- [ ] Set up firewall rules
- [ ] Enable rate limiting
- [ ] Implement authentication
- [ ] Regular security audits
- [ ] Keep dependencies updated
- [ ] Monitor for suspicious activity
- [ ] Set up automated backups
- [ ] Implement disaster recovery plan

---

## Performance Tuning

### Database
```sql
-- Optimize for many reads
ALTER SYSTEM SET shared_buffers = '256MB';
ALTER SYSTEM SET effective_cache_size = '1GB';
ALTER SYSTEM SET work_mem = '16MB';

-- Reload configuration
SELECT pg_reload_conf();
```

### Backend
- Adjust connection pool sizes
- Tune monitoring intervals
- Enable query caching
- Use production build (--release)
- Profile with `cargo flamegraph`

---

## Support

For issues and questions:
- GitHub Issues: [repository-url]
- Documentation: [docs-url]
- Discord: [discord-invite]
