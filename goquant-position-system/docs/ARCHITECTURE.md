# System Architecture

## Overview

The GoQuant Position System is a comprehensive position management platform for perpetual DEX trading on Solana. The system consists of on-chain programs, off-chain backend services, and real-time monitoring components.

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                         Clients                              │
│  (Web App, Mobile App, Trading Bots)                        │
└─────────────┬───────────────────────────┬───────────────────┘
              │                           │
              │ HTTP/REST                 │ WebSocket
              │                           │
┌─────────────▼───────────────────────────▼───────────────────┐
│                    Backend Service (Rust)                    │
│  ┌────────────┐  ┌──────────────┐  ┌──────────────────┐    │
│  │ API Server │  │ WebSocket    │  │ Position Monitor │    │
│  │  (Axum)    │  │   Server     │  │   (Background)   │    │
│  └────────────┘  └──────────────┘  └──────────────────┘    │
│         │                │                    │              │
│  ┌──────▼────────────────▼────────────────────▼──────────┐  │
│  │          Position Manager                             │  │
│  │  ┌──────────────────┐  ┌──────────────────────────┐  │  │
│  │  │ Margin Calculator│  │     P&L Tracker          │  │  │
│  │  └──────────────────┘  └──────────────────────────┘  │  │
│  └───────────────────────────────────────────────────────┘  │
└────────────┬─────────────────────────────┬──────────────────┘
             │                             │
             │ SQL                         │ RPC/WebSocket
             │                             │
┌────────────▼─────────────┐  ┌───────────▼──────────────────┐
│   PostgreSQL Database    │  │    Solana Blockchain         │
│  ┌────────────────────┐  │  │  ┌────────────────────────┐  │
│  │ Positions          │  │  │  │  Position Program      │  │
│  │ Trades             │  │  │  │    (Anchor)            │  │
│  │ Liquidations       │  │  │  └────────────────────────┘  │
│  │ Price History      │  │  │                              │
│  │ User Stats         │  │  │  ┌────────────────────────┐  │
│  └────────────────────┘  │  │  │  Price Oracle          │  │
└──────────────────────────┘  │  │    (Pyth/Switchboard)  │  │
                              │  └────────────────────────┘  │
                              └──────────────────────────────┘
```

## Components

### 1. On-Chain Program (Solana)

**Technology:** Anchor Framework (Rust)

**Responsibilities:**
- Initialize and manage position accounts on-chain
- Update position state with price feeds
- Execute position closures
- Trigger liquidations
- Enforce on-chain constraints and validations

**Key Instructions:**
- `initialize_position`: Create a new position account
- `update_position`: Update position size and P&L
- `close_position`: Close a position and settle
- `liquidate_position`: Liquidate under-collateralized positions

### 2. Backend Service

**Technology:** Rust with Tokio async runtime

#### 2.1 API Server (Axum)
- RESTful API endpoints for position management
- HTTP request handling
- Input validation and error handling
- CORS support for web clients

#### 2.2 WebSocket Server
- Real-time position updates
- Price feed streaming
- Liquidation alerts
- Bi-directional communication with clients

#### 2.3 Position Monitor
- Background task running at configured intervals
- Monitors all active positions
- Checks for liquidation conditions
- Updates unrealized P&L
- Triggers alerts and notifications

#### 2.4 Position Manager
- Core business logic for position operations
- Coordinates between database and blockchain
- Position lifecycle management
- Integration with margin calculator and P&L tracker

#### 2.5 Margin Calculator
- Calculates required margin for positions
- Determines liquidation prices
- Validates leverage limits
- Computes margin ratios

#### 2.6 P&L Tracker
- Calculates unrealized P&L
- Tracks realized P&L on position closure
- Aggregates user statistics
- ROI calculations

### 3. Database (PostgreSQL)

**Tables:**
- **positions**: Active positions with current state
- **trades**: Historical closed positions
- **liquidations**: Record of liquidated positions
- **margin_calls**: Margin call notifications
- **price_history**: Historical price data
- **user_stats**: Aggregated user statistics
- **funding_rates**: Funding rate history
- **system_settings**: Configuration parameters

### 4. Price Oracle Integration

**Supported Oracles:**
- Pyth Network (primary)
- Switchboard (secondary)

**Usage:**
- Real-time price feeds for position valuation
- Mark price calculation
- Liquidation price monitoring

## Data Flow

### Opening a Position

```
1. Client sends POST /positions request
2. API Server validates request
3. Position Manager calculates margin & liquidation price
4. Insert position record in database
5. Call on-chain program to create position account
6. Return position details to client
7. Position Monitor starts tracking the position
```

### Position Update Flow

```
1. Position Monitor fetches current prices from oracle
2. For each active position:
   a. Calculate unrealized P&L
   b. Update database record
   c. Check if liquidation needed
   d. Broadcast update via WebSocket
3. If liquidation threshold reached:
   a. Call on-chain liquidate instruction
   b. Record liquidation in database
   c. Send liquidation alert to user
```

### Closing a Position

```
1. Client sends POST /positions/:id/close
2. Position Manager fetches position details
3. Calculate realized P&L
4. Call on-chain close instruction
5. Move record from positions to trades table
6. Update user statistics
7. Return realized P&L to client
```

## Security Considerations

### On-Chain
- Program ownership verification
- Signer validation for all instructions
- Account ownership checks
- Integer overflow protection
- Proper account closure to prevent rent issues

### Backend
- Input validation on all API endpoints
- SQL injection prevention via parameterized queries
- Rate limiting (to be implemented)
- Authentication and authorization (to be implemented)
- Secure WebSocket connections (WSS in production)

### Database
- Connection pooling for performance
- Transaction isolation for consistency
- Regular backups
- Encryption at rest and in transit

## Scalability

### Current Capacity
- ~1000 positions per second (database)
- ~100 concurrent WebSocket connections
- ~10,000 active positions

### Scaling Strategies
1. **Horizontal Scaling:**
   - Multiple backend instances behind load balancer
   - Database read replicas
   - Redis cache for hot data

2. **Vertical Scaling:**
   - Increase database resources
   - Optimize queries and indexes
   - Connection pool tuning

3. **Sharding:**
   - Partition positions by user_id
   - Separate databases for historical data
   - Market-specific databases

## Monitoring & Observability

### Metrics
- Position count by market
- Average P&L per user
- Liquidation rate
- API response times
- WebSocket connection count
- Database query performance

### Logging
- Structured JSON logs
- Log levels: ERROR, WARN, INFO, DEBUG
- Request/response logging
- Error tracking and alerting

### Health Checks
- Database connectivity
- Solana RPC connectivity
- Oracle data freshness
- Background task status

## Future Enhancements

1. **Advanced Features:**
   - Stop-loss and take-profit orders
   - Trailing stops
   - Multi-collateral support
   - Cross-margin mode

2. **Performance:**
   - GraphQL API
   - Redis caching layer
   - Event sourcing architecture
   - CQRS pattern implementation

3. **Security:**
   - JWT authentication
   - Role-based access control
   - 2FA support
   - Audit logging

4. **Analytics:**
   - Advanced charting
   - Trading analytics dashboard
   - Risk metrics
   - Portfolio analysis
