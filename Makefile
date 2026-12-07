# Local settings shared with docker/compose.yaml, bacon and cargo.
-include .env.local
export

.PHONY: lint
lint:
	bacon clippy

.PHONY:format
format:
	cargo fmt

.PHONY: test
test:
	bacon test

# Command to use in CI as bacon is an interactive
# tool meant more for local development.
.PHONY: test-ci
test-ci:
	cargo test --workspace --exclude web-server -- --no-capture

.PHONY: server
server:
	bacon server

.PHONY: test-client
test-client:
	bacon test-client

# Runs the stack and rebuilds it when the sources change.
COMPOSE := docker compose -f docker/compose.yaml --env-file .env.local

.PHONY: up
up:
	$(COMPOSE) up --build --watch

.PHONY: db
db:
	$(COMPOSE) up -d --wait db

.PHONY: down
down:
	$(COMPOSE) down

# Runs psql inside db container.
.PHONY: psql
psql:
	docker exec -it -u postgres golion-db-1  psql

# Db Operations

.PHONY: recreate-db
recreate-db:
	cargo run --package migrations -- fresh

.PHONY: create-migration
create-migration:
	sea-orm-cli migrate generate -d crates/migrations ${MIGRATION_NAME} --universal-time

.PHONY: migrate
migrate:
	cargo run --package migrations -- up

.PHONY: migrate-status
migrate-status:
	cargo run --package migrations -- status

.PHONY: roll-back-last
roll-back-last:
	cargo run --package migrations -- down -n 1

# Generates entities reflecting database.
ENTITY_DIR := ./crates/libs/lib-core/src/entity

.PHONY: generate-entities
generate-entities:
	sea-orm-cli generate entity \
	    --database-url $(DATABASE_URL) \
	    --output-dir $(ENTITY_DIR) \
	    --with-serde both \
	    --entity-format dense \
	    --date-time-crate chrono \
	    --serde-skip-deserializing-primary-key
