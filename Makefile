HOST_UID := $(shell id -u)
HOST_GID := $(shell id -g)
export HOST_UID HOST_GID

DC := docker compose
CERT := docker/certs/service-center-rust.localhost.pem
CERT_KEY := docker/certs/service-center-rust.localhost-key.pem

.PHONY: up down certs sh app cargo npm ng api-diff fresh demo schema-diff import-php-data test test-db test-rust test-js e2e format lint logs release release-worktree trial

up: .env $(CERT)
	$(DC) up -d --build

down:
	$(DC) down

certs: $(CERT)

$(CERT):
	mkcert -cert-file $(CERT) -key-file $(CERT_KEY) service-center-rust.localhost "*.service-center-rust.localhost"

# a new .env gets its own APP_KEY, the key that encrypts cookies and sessions
.env:
	sed "s|^APP_KEY=.*|APP_KEY=base64:$$(openssl rand -base64 32)|" .env.example > .env

sh:
	$(DC) exec app bash

# one of the app's console commands, e.g. make app c="migrate:status"
app:
	$(DC) exec app cargo run --quiet -- $(c)

cargo:
	$(DC) exec app cargo $(c)

npm:
	$(DC) exec frontend npm $(c)

ng:
	$(DC) exec frontend npx ng $(c)

# the Rust app's API types against the PHP version's api-schema.ts, which stays until parity (ideas/014)
api-diff:
	$(DC) exec -T app cargo run --quiet -- api:export frontend/openapi.json
	$(DC) exec -T frontend node scripts/api-diff.mjs openapi.json

fresh:
	$(DC) exec app cargo run --quiet -- migrate:fresh --seed

demo:
	$(DC) exec app cargo run --quiet -- db:seed demo

# the schema the migrations build against the PHP version's (ideas/003); prints nothing but a confirmation when equal
schema-diff:
	$(DC) exec -T app bin/schema-diff

# replaces this app's data with a PHP database's: PHP_DATABASE_URL in .env, or make import-php-data from="postgres://…"
import-php-data:
	$(DC) exec app bin/import-php-data $(from)

# tests (ideas/009): cargo test and Vitest; pass arguments with c="…", e.g. make test-rust c="clients"
test: test-rust test-js

# the init script creates the tests' database on a new volume; this creates it on an existing one
test-db:
	@$(DC) exec -T db sh -c 'psql -U "$$POSTGRES_USER" -d postgres -tAc "select 1 from pg_database where datname = '"'"'service_center_testing'"'"'" | grep -q 1 \
		|| createdb -U "$$POSTGRES_USER" service_center_testing'

# Laravel Rust's tests lease numbered copies of the database they're pointed at (service_center_testing_1, …)
test-rust: test-db
	$(DC) exec app sh -c 'DATABASE_URL="$${DATABASE_URL%/*}/service_center_testing" cargo test $(c)'

test-js:
	$(DC) exec frontend npx ng test --watch=false $(c)

# Playwright against the running app at https://service-center-rust.localhost
e2e:
	$(DC) --profile e2e run --rm e2e npx playwright test $(c)

format:
	$(DC) exec app cargo fmt
	$(DC) exec frontend npx prettier --write .

lint:
	$(DC) exec app cargo clippy --all-targets

logs:
	$(DC) logs -f

# the upload-ready package in release/ (ideas/021, docs/deployment.md): from the last commit, or from the files as they
# are; ARCH=x86_64 or ARCH=aarch64 for a server with another processor than this machine
release:
	docker/release/build.sh

release-worktree:
	docker/release/build.sh --worktree

# a Debian 12 server with systemd, PostgreSQL 15 and Caddy to try packages on (ideas/021): make trial p=release/<package>
trial:
	docker/trial/start.sh $(p)
