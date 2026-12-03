# The kitchen (playground/), deployed on Atlasflow as a preview of the kit
FROM node:26.12.1-bookworm-slim AS build
WORKDIR /app
RUN npm install -g pnpm@12.15.0
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY . .
ENV NUXT_APP_BASE_URL=/ui/
RUN pnpm exec nuxt build playground

FROM node:26.12.1-bookworm-slim AS runtime
WORKDIR /app
# Atlasflow routes traffic and health checks to port 3000
ENV NODE_ENV=production HOST=0.0.0.0 PORT=3000 NUXT_APP_BASE_URL=/ui/
COPY --from=build --chown=node:node /app/playground/.output ./.output
USER node
EXPOSE 3000
CMD ["node", ".output/server/index.mjs"]
