# Rust + PostgreSQL Template

Reusable database setup with testcontainers for ephemeral tests.

## Usage

```bash
# Extract into your project dir
mkdir myproject && cd myproject
tar -xzvf rust-postgres-template.tar.gz

# Tests (ephemeral - no docker needed)
make test-db

# Production
make up          # Start postgres
make psql        # Connect
make down        # Stop

# Production connection test
make up
make test-production
```

## Structure

```
├── docker-compose.yml    # Production postgres
├── .env                  # Working config (edit if needed)
├── .env.example          # Template
├── migrations/           # SQL migrations
├── tests/
│   ├── common/mod.rs     # TestDb (testcontainers)
│   └── db_test.rs        # Tests
├── Makefile
└── Cargo.toml
```

## Customization

1. Edit `.env` and `Cargo.toml` with your app name
2. Replace `migrations/001_init.sql` with your schema
3. Add your tests to `tests/db_test.rs`
