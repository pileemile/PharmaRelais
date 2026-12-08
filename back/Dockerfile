# syntax=docker/dockerfile:1
# Back PharmaRelais (Rust). Build en deux étapes : compilation, puis image d'exécution minimale.

FROM rust:1.98-slim-bookworm AS build
WORKDIR /app

# 1. Dépendances seules, mises en cache tant que Cargo.toml / Cargo.lock ne changent pas.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src

# 2. Le code du back.
COPY src ./src
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

# Image d'exécution : pas de shell, pas de gestionnaire de paquets, utilisateur non root.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /app/target/release/pharmarelais-back /usr/local/bin/pharmarelais-back
ENV ADRESSE=0.0.0.0:4010
EXPOSE 4010
USER nonroot
ENTRYPOINT ["/usr/local/bin/pharmarelais-back"]
