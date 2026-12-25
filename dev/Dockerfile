# Everything needed to build and test Mazu on a Linux server, so nothing is installed on the server itself.
FROM node:24-bookworm AS node
FROM rust:1-bookworm
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx
RUN apt-get update && apt-get install -y --no-install-recommends \
    libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf file xdg-utils \
    webkit2gtk-driver xvfb xauth dbus-x11 imagemagick xdotool \
    gcc-mingw-w64-x86-64 g++-mingw-w64-x86-64 nsis \
  && rm -rf /var/lib/apt/lists/*
RUN rustup component add clippy rustfmt && rustup target add x86_64-pc-windows-gnu
RUN cargo install tauri-cli --version "^2" --locked && cargo install tauri-driver --locked && rm -rf /usr/local/cargo/registry
ENV CARGO_HOME=/work/.cache/cargo PATH=/usr/local/cargo/bin:$PATH HOME=/work/.cache/home
WORKDIR /work
