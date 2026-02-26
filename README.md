# Sentry Rust API

A high-performance Rust implementation of the Sentry API using Axum, Tokio, and SQLx.

## Features

- **Fast**: Built with Rust for maximum performance
- **Type-safe**: Uses SQLx for compile-time checked SQL queries
- **API Compatible**: Implements Sentry's `/api/0/` REST endpoints
- **Event Ingestion**: SDK-compatible `/api/{project}/store/` endpoint
- **Issue Tracking**: Full CRUD for issues (groups) and events
- **Authentication**: JWT-based auth with Argon2 password hashing
- **Multi-tenancy**: Organizations, projects, and teams

## Tech Stack

- **Framework**: Axum 0.7
- **Database**: PostgreSQL with SQLx
- **Cache**: Redis
- **Async Runtime**: Tokio
- **Auth**: JWT + Argon2

## Quick Start

### Prerequisites

- Rust 1.75+
- PostgreSQL 15+
- Redis 7+

### Environment Setup

```bash
# Copy example environment file
cp .env.example .env

# Edit .env with your settings
DATABASE_URL=postgres://sentry:sentry@localhost:5432/sentry
JWT_SECRET=your-secret-key-here
```

### Database Setup

```bash
# Create database
createdb sentry

# Run migrations
psql -d sentry -f migrations/001_initial_schema.sql
```

### Run with Docker Compose

```bash
# Start all services
docker-compose up -d

# Or build and run manually
cargo build --release
./target/release/sentry-rust-api
```

### Run Locally

```bash
# Install dependencies
cargo build

# Run the server
cargo run
```

## API Endpoints

### Health
- `GET /health` - Health check

### Authentication
- `POST /api/0/auth/` - Login

### Organizations
- `GET /api/0/organizations/` - List organizations
- `POST /api/0/organizations/` - Create organization
- `GET /api/0/organizations/{slug}/` - Get organization
- `PUT /api/0/organizations/{slug}/` - Update organization
- `DELETE /api/0/organizations/{slug}/` - Delete organization

### Projects
- `GET /api/0/organizations/{slug}/projects/` - List projects
- `POST /api/0/organizations/{slug}/projects/` - Create project
- `GET /api/0/projects/{org}/{project}/` - Get project
- `PUT /api/0/projects/{org}/{project}/` - Update project
- `DELETE /api/0/projects/{org}/{project}/` - Delete project

### Teams
- `GET /api/0/organizations/{slug}/teams/` - List teams
- `POST /api/0/organizations/{slug}/teams/` - Create team
- `GET /api/0/teams/{org}/{team}/` - Get team
- `PUT /api/0/teams/{org}/{team}/` - Update team
- `DELETE /api/0/teams/{org}/{team}/` - Delete team

### Issues (Groups)
- `GET /api/0/organizations/{slug}/issues/` - List issues
- `GET /api/0/projects/{org}/{project}/issues/` - List project issues
- `GET /api/0/issues/{id}/` - Get issue details
- `PUT /api/0/issues/{id}/` - Update issue
- `PUT /api/0/issues/{id}/status/` - Update issue status

### Events
- `GET /api/0/projects/{org}/{project}/events/` - List events
- `GET /api/0/issues/{id}/events/` - List issue events
- `GET /api/0/events/{id}/` - Get event details
- `POST /api/{project}/store/` - Ingest event (SDK endpoint)

## Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | - | PostgreSQL connection string |
| `REDIS_URL` | - | Redis connection string |
| `SERVER_HOST` | 0.0.0.0 | Server bind address |
| `SERVER_PORT` | 8080 | Server port |
| `JWT_SECRET` | - | JWT signing secret |
| `JWT_EXPIRY_HOURS` | 24 | JWT token expiry |
| `LOG_LEVEL` | info | Logging level |
| `ENABLE_PROMETHEUS` | true | Enable metrics endpoint |
| `PROMETHEUS_PORT` | 9090 | Metrics port |

## Development

```bash
# Run with hot reload (requires cargo-watch)
cargo watch -x run

# Run tests
cargo test

# Check code
cargo clippy -- -D warnings

# Format code
cargo fmt
```

## Architecture

```
sentry-rust-api/
├── src/
│   ├── main.rs           # Application entry point
│   ├── lib.rs            # Library exports
│   ├── config.rs         # Configuration management
│   ├── error.rs          # Error types
│   ├── telemetry.rs      # Logging/tracing
│   ├── app.rs            # Axum app builder
│   ├── auth/             # Authentication module
│   ├── api/              # API routes
│   │   └── v0/           # API version 0
│   ├── db/               # Database layer
│   │   └── models/       # SQLx models
│   ├── core/             # Business logic
│   ├── services/         # External services
│   └── utils/            # Utilities
├── migrations/           # SQL migrations
├── tests/                # Integration tests
└── Cargo.toml           # Dependencies
```

## License

MIT
