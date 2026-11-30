FROM node:24-bookworm-slim AS builder
WORKDIR /web
COPY package*.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM node:24-bookworm-slim
WORKDIR /web
ENV NODE_ENV=production
COPY --from=builder --chown=node:node /web/build ./build
COPY --from=builder --chown=node:node /web/package.json ./package.json
USER node
EXPOSE 3000
CMD ["node", "build"]
