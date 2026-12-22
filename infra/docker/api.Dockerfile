# syntax=docker/dockerfile:1
# Imagem da API Rust. Contexto de build: raiz do repositório
# (as migrations em database/ são embutidas no binário pelo sqlx::migrate!).
#
#   docker build -f infra/docker/api.Dockerfile -t gestao-api .

ARG RUST_VERSION=1.100.1

# ---- build: compila em modo release com cache de dependências do BuildKit ----
FROM rust:${RUST_VERSION}-slim-trixie AS build
WORKDIR /src

COPY rust-toolchain.toml ./
COPY apps/api ./apps/api
COPY database/migrations ./database/migrations

WORKDIR /src/apps/api
# As consultas são conferidas com os metadados versionados em .sqlx, sem banco no build.
ENV SQLX_OFFLINE=true
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/src/apps/api/target,sharing=locked \
    cargo build --release --locked \
    && cp target/release/api /usr/local/bin/api

# ---- runtime: distroless, sem shell nem gerenciador de pacotes, usuário não-root ----
FROM gcr.io/distroless/cc-debian13:nonroot AS runtime

COPY --from=build /usr/local/bin/api /usr/local/bin/api

USER nonroot:nonroot
ENV API_ENV=production \
    API_LOG_FORMAT=json \
    API_BIND_ADDR=0.0.0.0:8080
EXPOSE 8080

# Sem curl na imagem: o próprio binário faz o health check (GET /health/live).
HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/api", "healthcheck"]

ENTRYPOINT ["/usr/local/bin/api"]
CMD ["serve"]
