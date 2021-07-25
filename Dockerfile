FROM rust:latest

# Update OS and install libs
RUN apt-get update && apt-get upgrade -y && apt-get autoremove && apt-get autoclean && apt-get install -y libgdal-dev

# Adds rustup components
RUN rustup component add rustfmt
RUN rustup component add clippy

# Adds libraries
RUN cargo install cargo-tarpaulin
