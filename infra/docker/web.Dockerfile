# syntax=docker/dockerfile:1
# Imagem do frontend SvelteKit (adapter-node). Contexto de build: raiz do repositório.
#
#   docker build -f infra/docker/web.Dockerfile -t gestao-web .

ARG NODE_VERSION=26.4.0
ARG ALPINE_VERSION=3.24
ARG PNPM_VERSION=12.30.1

# ---- base: Node + pnpm (o Node 26 não traz mais o corepack) ----
FROM node:${NODE_VERSION}-alpine${ALPINE_VERSION} AS base
ARG PNPM_VERSION
RUN npm install --global --ignore-scripts "pnpm@${PNPM_VERSION}" && npm cache clean --force
WORKDIR /repo
COPY pnpm-workspace.yaml pnpm-lock.yaml package.json ./
COPY apps/web/package.json apps/web/

# ---- build: todas as dependências, build de produção ----
FROM base AS build
RUN --mount=type=cache,id=pnpm-store,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile --filter web --ignore-scripts
COPY apps/web apps/web
RUN pnpm --filter web build

# ---- prod-deps: só as dependências de runtime ----
FROM base AS prod-deps
RUN --mount=type=cache,id=pnpm-store,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile --filter web --prod --ignore-scripts

# ---- runtime: sem pnpm, sem código-fonte, usuário não-root ----
FROM node:${NODE_VERSION}-alpine${ALPINE_VERSION} AS runtime
ENV NODE_ENV=production \
    HOST=0.0.0.0 \
    PORT=3000
WORKDIR /repo/apps/web

COPY --from=prod-deps /repo/node_modules /repo/node_modules
COPY --from=prod-deps /repo/apps/web/node_modules ./node_modules
COPY --from=build /repo/apps/web/build ./build
COPY apps/web/package.json ./

USER node
EXPOSE 3000

HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
    CMD ["node", "-e", "fetch('http://127.0.0.1:3000/healthz').then((r) => process.exit(r.ok ? 0 : 1), () => process.exit(1))"]

CMD ["node", "build"]
