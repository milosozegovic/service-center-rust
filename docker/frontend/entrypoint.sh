#!/bin/sh
set -e

if [ ! -x node_modules/.bin/ng ]; then
    npm ci --no-fund
fi

exec "$@"
