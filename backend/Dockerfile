# Pull official rust image for debian
FROM rust:1-trixie AS chef
# Install cargo-chef for faster build time
RUN cargo install cargo-chef
WORKDIR /app

# LAYER 1

# Generate the recipe.json ( The file cargo chef uses )
FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY backend ./backend

# Required since desktop is a member of root cargo.toml
COPY desktop/Cargo.toml ./desktop/Cargo.toml
RUN mkdir -p desktop/src && echo "fn main() {}" > desktop/src/main.rs

# Generate the recipe.json
RUN cargo chef prepare --recipe-path recipe.json

# LAYER 2

# Compile dependencies
FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build dependencies - this is the caching Docker layer!
RUN cargo chef cook --release --package backend --recipe-path recipe.json
# Build application
COPY Cargo.toml Cargo.lock ./
COPY shared ./shared
COPY backend ./backend

# Required since desktop is a member of root cargo.toml
COPY desktop/Cargo.toml ./desktop/Cargo.toml
RUN mkdir -p desktop/src && echo "fn main() {}" > desktop/src/main.rs
RUN cargo build --release --bin backend

# LAYER 3

# We do not need the Rust toolchain to run the binary!
FROM debian:trixie-slim AS runtime
WORKDIR /app
# Copy only the compiled backend binary; nothing else from the builder is needed
COPY --from=builder /app/target/release/backend /usr/local/bin/backend
ENTRYPOINT ["/usr/local/bin/backend"]
