# syntax=docker/dockerfile:1
# Front du comptoir PharmaRelais : build Angular, puis fichiers statiques servis par nginx.
# nginx relaie /api vers le back : le navigateur ne voit qu'une origine (pas de CORS),
# et le cookie SESSION part avec chaque requête.

FROM node:24-alpine AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY angular.json tsconfig.json tsconfig.app.json ./
COPY public ./public
COPY src ./src
RUN npx ng build --configuration production

# nginx sans droits root, écoute sur 8080.
FROM nginxinc/nginx-unprivileged:1.29-alpine
COPY nginx/default.conf.template /etc/nginx/templates/default.conf.template
COPY --from=build /app/dist/front/browser /usr/share/nginx/html
# Adresse du back, remplacée dans le modèle de configuration au démarrage.
ENV API_URL=http://back:4010
EXPOSE 8080
