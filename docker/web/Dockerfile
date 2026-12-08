FROM nginx:1.30-alpine

# the image fills in ${HTTPS_PORT} from the environment and writes conf.d/default.conf
COPY docker/web/default.conf.template /etc/nginx/templates/default.conf.template
COPY docker/web/app_proxy_params /etc/nginx/app_proxy_params
