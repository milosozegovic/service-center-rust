# Deployment

How to put Service Center on a server for one business, and keep it updated. Each business has its own installation: its own account on the server, domain, files and database. Several businesses can share one server. The reasons behind this setup are in [ideas/010](../ideas/010-hosting-and-deployment.md) and [ideas/021](../ideas/021-phase-10-going-live.md).

## Requirements

- **A 64-bit Linux server,** such as Debian 12 or Ubuntu 24.04, with the processor the package was built for (`x86_64` or `aarch64`).
- **SSH access** with `sudo`, and `bash`, `tar`, `rsync` and cron.
- **PostgreSQL 15 or newer, built with ICU** (the standard packages are). The database user must be able to create schemas, or `core`, `crm`, `work`, `inventory` and `billing` must exist already.
- **`pg_dump` and `pg_restore`** as new as the database server, for the app's own backups (the `postgresql-client` package). Without them, see [Backups](#backups).
- **Caddy,** which ends HTTPS and gets its certificate by itself, or another reverse proxy.
- **systemd,** which keeps the app running.

On the server, `./service-center app:check` checks all of this.

## Building a package

On a development machine, from the repository:

```sh
make release                  # from the last commit
make release-worktree         # from the files as they are now, for trying a package before committing
ARCH=x86_64 make release      # for a server with another processor than this machine
```

The package is `release/service-center-<version>-<processor>.tar.gz`, where the version is the commit's date and hash, such as `2026.12.13-310848e`; a package of the working tree adds `-dirty` and the time. It's built in Docker, and has everything the server needs: one program, `service-center`, with the database migrations, translations and document templates inside it, and the built Angular app. The server needs neither Rust nor Node.

A package for another processor is built under emulation, which takes several times longer.

## First installation

The examples use the account `servis` for the business, the domain `servis.example.com` and the port `8001`. Each installation on a server needs its own account, database and port.

1. **Create the account and the database:**

   ```sh
   sudo adduser --disabled-password servis
   sudo -u postgres createuser --pwprompt servis
   sudo -u postgres createdb --owner=servis servis
   ```

2. **Upload and unpack the package** as that account, such as into `~/releases`:

   ```sh
   mkdir -p ~/releases && tar -xzf service-center-<version>-<processor>.tar.gz -C ~/releases
   ```

   It unpacks into `~/releases/service-center-<version>/`. If that folder is there from an earlier upload, delete it first, so no files are left over.

3. **Copy it into place:**

   ```sh
   ~/releases/service-center-<version>/bin/deploy ~/service-center
   ```

   This copies the files and creates `~/service-center/.env` from `.env.production.example`, readable only by the account.
4. **Fill in `.env`:**
   - `APP_URL`: the exact address users open, because the app only answers requests for it;
   - `DATABASE_URL`, such as `postgres://servis:<password>@127.0.0.1:5432/servis`;
   - `SERVER_PORT`, free on the server;
   - `PRIMEUI_LICENSE`.
5. **Install:**

   ```sh
   cd ~/service-center && ./service-center app:install
   ```

   This creates the app key and checks the server, stopping on a failure. Then it runs the migrations and the seeders: the roles, the first account, the location, the units and the Power tool service template. With `DEFAULT_USER_PASSWORD` left empty, it prints the first account's password once. The owner changes it after signing in.
6. **Start the service,** with the unit in the package's `deploy/`:

   ```sh
   sudo cp ~/service-center/deploy/service-center@.service /etc/systemd/system/
   sudo systemctl daemon-reload
   sudo systemctl enable --now service-center@servis
   ```

7. **Let the account restart it,** which updates do, with the line in `deploy/sudoers`:

   ```sh
   sudo visudo -f /etc/sudoers.d/service-center-servis
   ```

8. **Add the site to Caddy,** from `deploy/Caddyfile`, with the domain and the port, then `sudo systemctl reload caddy`. Caddy gets the certificate once the domain points to the server.
9. **Add the cron entry** (see [Cron](#cron)).
10. **Keep a copy of `.env`** somewhere safe, such as a password manager. It holds the app key and the database password.
11. **Sign in**, and fill in the business's details under Settings.

## Reverse proxy

`deploy/Caddyfile` passes every request to the app, and lets browsers keep Angular's files, whose names change with each version, for a year. The app sends the security headers itself, and `TRUSTED_PROXIES=127.0.0.1` lets it see that the request came over HTTPS.

**With nginx** instead, the same in its terms:

```nginx
server {
    listen 443 ssl;
    http2 on;
    server_name servis.example.com;

    location ~* "-[A-Za-z0-9_-]+\.(js|css|woff2?|ttf|eot|svg)$" {
        proxy_pass http://127.0.0.1:8001;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_hide_header Cache-Control;
        add_header Cache-Control "public, max-age=31536000, immutable";
    }

    location / {
        proxy_pass http://127.0.0.1:8001;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

**Behind a CDN or load balancer** that ends HTTPS before Caddy (Cloudflare, for example), add its addresses to `TRUSTED_PROXIES`, or set it to `*`.

## Cron

One entry in the account's crontab (`crontab -e`), every minute:

```cron
* * * * * cd /home/servis/service-center && ./service-center schedule:run > /dev/null 2>&1
```

It runs the nightly backup at 03:00 business time and a heartbeat that `app:check` uses to see that cron runs. `./service-center schedule:list` shows what's scheduled.

## Updating

1. **Upload and unpack the new package**, as for the first installation.
2. **Run its `bin/deploy`** with the same folder:

   ```sh
   ~/releases/service-center-<new version>/bin/deploy ~/service-center
   ```

It then:

1. puts the app in maintenance mode: users see "the app is being updated, try again in a minute";
2. takes a backup, and stops without changing anything if that fails;
3. replaces the files, keeping `.env` and `storage/`, and removes the old version's;
4. runs the migrations and restarts the service;
5. runs `app:check` and brings the app back.

`bin/deploy --no-backup` skips the backup, for servers without `pg_dump` that have backups of their own. `SERVICE_RESTART` replaces the restart command, such as `SERVICE_RESTART="systemctl --user restart service-center"`.

Open tabs keep working: the first time they open a page whose code changed, they reload by themselves.

**A new version can add settings.** Their defaults cover them, and `app:check` lists any key that's in `.env.production.example` but not in `.env`.

## Going back

If an update fails, the app stays in maintenance mode, and the script says so. To go back to the previous version:

1. **Restore the backup** that the update took; its name is in the script's output:

   ```sh
   cd ~/service-center && ./service-center app:restore storage/app/backups/service-center-<date-time>.dump
   ```

2. **Deploy the previous package** with its own `bin/deploy --no-backup`, which brings the app back. Keep the last few packages in `~/releases` for this.

The migrations only go forward, so going back is always a restore.

## Backups

- **Every night at 03:00**, and before every update, `./service-center app:backup` dumps the database into `storage/app/backups/`, as `service-center-<date-time>.dump`.
- **Dumps older than 14 days** are removed (`BACKUP_KEEP_DAYS`), but never the newest.
- **They stay on the server.** Download them from time to time, or use the server's own backups as well, until there's a copy off the server.
- **Without `pg_dump`** on the server, set `BACKUP_ENABLED=false` in `.env`: the nightly backup stops, and the server's backups have to do. `BACKUP_PG_DUMP` and `BACKUP_PG_RESTORE` point to tools that aren't on the path.

`.env` isn't in the dumps. Keep it safe separately.

### Restoring

```sh
cd ~/service-center
./service-center app:restore storage/app/backups/service-center-<date-time>.dump
./service-center up
```

`app:restore` asks first, then puts the app in maintenance mode. It empties the database, including tables a later version added, and loads the dump with `pg_restore`. Everything that changed after the dump was taken is gone. The app stays in maintenance mode until `./service-center up`, so you can check it first.

`pg_restore` complains about `transaction_timeout` when `pg_dump` is newer than the database server. `app:restore` ignores that, and schemas that already exist.

## Changing settings

The app reads `.env` when it starts. After any change, restart it: `sudo systemctl restart service-center@servis`.

## When something's wrong

- **`./service-center app:check`** shows what the server is missing.
- **Logs:** `journalctl -u service-center@servis` for everything, and `storage/logs/` for warnings and errors, a file a day, kept for 14 days.
- **Stuck in maintenance mode** after a failed update: fix the cause and run the same `bin/deploy` again, or [go back](#going-back). `./service-center up` alone would run the new version on a database it only partly migrated.
- **The site answers 502:** the service isn't running. `systemctl status service-center@servis` says why, often a wrong `DATABASE_URL` or a port that's taken.
- **Signing in works, but every page says the session expired**, or API calls get 401: `APP_URL` doesn't match the address in the browser, or `TRUSTED_PROXIES` doesn't include the proxy, so the app thinks the request came over plain HTTP.
- **`/up`** answers 200 while the app's process runs, in maintenance mode too, for an uptime monitor. `/api/user` answers 503 in maintenance mode, and 401 otherwise.
