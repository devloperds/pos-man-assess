# API Documentation

## Overview

The GoQuant Position System provides a RESTful API for managing trading positions and a WebSocket API for real-time updates.

## Base URL

```
HTTP API: http://localhost:8080
WebSocket: ws://localhost:9090
```

## Authentication

Currently, authentication is handled through user_id. Future versions will implement proper JWT-based authentication.

---

## REST API Endpoints

### Health Check

**GET** `/health`

Check if the API server is running.

**Response:**
```json
{
  "success": true,
  "data": "OK",
  "error": null
}
```

---

### Open Position

**POST** `/positions`

Open a new trading position.

**Request Body:**
```json
{
  "user_id": "string",
  "market": "SOL-PERP",
  "size": "10.5",
  "leverage": 10,
  "is_long": true,
  "entry_price": "50000.00"
}
```

**Parameters:**
- `user_id` (string): Unique identifier for the user
- `market` (string): Trading pair (e.g., "SOL-PERP", "BTC-PERP")
- `size` (decimal): Position size in base currency
- `leverage` (integer): Leverage multiplier (1-20)
- `is_long` (boolean): true for long position, false for short
- `entry_price` (decimal): Entry price for the position

**Response:**
```json
{
  "success": true,
  "data": {
    "id": 1,
    "user_id": "user123",
    "market": "SOL-PERP",
    "size": "10.5",
    "leverage": 10,
    "is_long": true,
    "entry_price": "50000.00",
    "margin": "52500.00",
    "unrealized_pnl": "0.00",
    "liquidation_price": "47000.00",
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
  },
  "error": null
}
```

---

### Get Position

**GET** `/positions/:id`

Retrieve details of a specific position.

**Response:**
```json
{
  "success": true,
  "data": {
    "id": 1,
    "user_id": "user123",
    "market": "SOL-PERP",
    "size": "10.5",
    "leverage": 10,
    "is_long": true,
    "entry_price": "50000.00",
    "margin": "52500.00",
    "unrealized_pnl": "5000.00",
    "liquidation_price": "47000.00",
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
  },
  "error": null
}
```

---

### Get User Positions

**GET** `/users/:user_id/positions`

Retrieve all positions for a specific user.

**Response:**
```json
{
  "success": true,
  "data": [
    {
      "id": 1,
      "user_id": "user123",
      "market": "SOL-PERP",
      "size": "10.5",
      "leverage": 10,
      "is_long": true,
      "entry_price": "50000.00",
      "margin": "52500.00",
      "unrealized_pnl": "5000.00",
      "liquidation_price": "47000.00",
      "created_at": "2024-01-01T00:00:00Z",
      "updated_at": "2024-01-01T00:00:00Z"
    }
  ],
  "error": null
}
```

---

### Close Position

**POST** `/positions/:id/close`

Close an existing position.

**Request Body:**
```json
{
  "exit_price": "51000.00"
}
```

**Response:**
```json
{
  "success": true,
  "data": "5000.00",
  "error": null
}
```

The response data contains the realized P&L.

---

## WebSocket API

### Connection

Connect to the WebSocket server:

```javascript
const ws = new WebSocket('ws://localhost:9090');

ws.onopen = () => {
  console.log('Connected to GoQuant Position System');
};
```

### Subscribe to Position Updates

**Message Format:**
```json
{
  "type": "subscribe",
  "channel": "positions",
  "user_id": "user123"
}
```

### Subscribe to Price Feed

**Message Format:**
```json
{
  "type": "subscribe",
  "channel": "prices",
  "market": "SOL-PERP"
}
```

### Position Update Event

```json
{
  "type": "position_update",
  "data": {
    "id": 1,
    "user_id": "user123",
    "market": "SOL-PERP",
    "unrealized_pnl": "5000.00",
    "current_price": "51000.00",
    "margin_ratio": "0.15"
  }
}
```

### Price Update Event

```json
{
  "type": "price_update",
  "data": {
    "market": "SOL-PERP",
    "price": "51000.00",
    "timestamp": "2024-01-01T00:00:00Z"
  }
}
```

### Liquidation Alert

```json
{
  "type": "liquidation_alert",
  "data": {
    "position_id": 1,
    "user_id": "user123",
    "market": "SOL-PERP",
    "current_price": "47500.00",
    "liquidation_price": "47000.00",
    "warning": "Position approaching liquidation"
  }
}
```

---

## Error Responses

All error responses follow this format:

```json
{
  "success": false,
  "data": null,
  "error": "Error message description"
}
```

Common HTTP status codes:
- `200 OK`: Successful request
- `400 Bad Request`: Invalid input
- `404 Not Found`: Resource not found
- `500 Internal Server Error`: Server error

---

## Rate Limits

Currently no rate limits are enforced. Production deployment will include:
- 100 requests per minute per user
- 1000 WebSocket messages per minute per connection

---

## Examples

### cURL Examples

Open a position:
```bash
curl -X POST http://localhost:8080/positions \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": "user123",
    "market": "SOL-PERP",
    "size": "10",
    "leverage": 10,
    "is_long": true,
    "entry_price": "50000"
  }'
```

Get user positions:
```bash
curl http://localhost:8080/users/user123/positions
```

### JavaScript Example

```javascript
// Open a position
const response = await fetch('http://localhost:8080/positions', {
  method: 'POST',
  headers: {
    'Content-Type': 'application/json',
  },
  body: JSON.stringify({
    user_id: 'user123',
    market: 'SOL-PERP',
    size: '10',
    leverage: 10,
    is_long: true,
    entry_price: '50000',
  }),
});

const result = await response.json();
console.log(result);
```
