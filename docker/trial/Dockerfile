# A server to try packages on (ideas/021): Debian 12 with systemd, PostgreSQL 15, Caddy and cron, as
# docs/deployment.md asks of one, and the business's account, servis. make trial starts it.
FROM debian:12

RUN apt-get update \
    && apt-get install -y --no-install-recommends systemd systemd-sysv dbus postgresql postgresql-client caddy cron \
        rsync sudo ca-certificates curl procps less \
    && rm -rf /var/lib/apt/lists/*

RUN adduser --disabled-password --gecos "" servis

# the trial's domain has no public certificate: Caddy's own CA, which the tests ignore
COPY Caddyfile /etc/caddy/Caddyfile

STOPSIGNAL SIGRTMIN+3
CMD ["/sbin/init"]
