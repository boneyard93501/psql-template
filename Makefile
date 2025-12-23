-include .env
export

.PHONY: help up down reset test test-db test-production test-db-interactive psql tables logs

help:
	@echo "Usage: make [target]"
	@echo ""
	@echo "Production (docker-compose):"
	@echo "  up       Start database"
	@echo "  down     Stop database"
	@echo "  reset    Destroy and restart (fresh db)"
	@echo "  psql     Connect to database"
	@echo "  tables   Show tables"
	@echo "  logs     Show logs"
	@echo ""
	@echo "Tests:"
	@echo "  test             Run all tests"
	@echo "  test-db          Ephemeral db tests (testcontainers)"
	@echo "  test-production  Production connection test"
	@echo "  test-db-interactive  Interactive (60s inspection)"

# =============================================================================
# PRODUCTION
# =============================================================================

up:
	docker-compose up -d

down:
	docker-compose down

reset:
	docker-compose down -v
	docker-compose up -d

psql: up
	@sleep 2
	psql postgres://$(DB_USER):$(DB_PASS)@$(DB_HOST):$(DB_PORT)/$(DB_NAME)

tables: up
	@sleep 2
	psql postgres://$(DB_USER):$(DB_PASS)@$(DB_HOST):$(DB_PORT)/$(DB_NAME) -c "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public';"

logs: up
	docker-compose logs -f

# =============================================================================
# TESTS
# =============================================================================

test:
	cargo test -- --nocapture

test-db:
	cargo test test_db -- --nocapture

test-production:
	cargo test test_production -- --nocapture

test-db-interactive:
	cargo test test_interactive -- --nocapture --ignored
