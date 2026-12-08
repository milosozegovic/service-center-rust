FROM node:24-slim

# run as the host user, so files written to the bind mount keep the host's ownership on Linux
ARG HOST_UID=1000
ARG HOST_GID=1000

RUN groupmod -o -g "$HOST_GID" node \
    && usermod -o -u "$HOST_UID" -g "$HOST_GID" node \
    && mkdir -p /frontend/node_modules \
    && chown -R node:node /frontend

COPY docker/frontend/entrypoint.sh /usr/local/bin/entrypoint

ENV NG_CLI_ANALYTICS=false

USER node
WORKDIR /frontend

ENTRYPOINT ["entrypoint"]
CMD ["npx", "ng", "serve", "--host", "0.0.0.0"]
