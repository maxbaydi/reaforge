# Окружения для сборки и проверки ReaForge под Linux.
#
# Собирает Ubuntu 22.04 — самая старая система с нужным WebKitGTK 4.1.
ARG SYSTEM=ubuntu:22.04

FROM rust:1.93.1-slim-bookworm AS rust

FROM ubuntu:22.04 AS build
ENV DEBIAN_FRONTEND=noninteractive \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    CARGO_TARGET_DIR=/target \
    PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
RUN apt-get update \
 && apt-get install --yes --no-install-recommends \
      build-essential ca-certificates dpkg-dev libssl-dev libwebkit2gtk-4.1-dev libxdo-dev lintian pkg-config \
 && rm -rf /var/lib/apt/lists/*
COPY --from=rust /usr/local/rustup /usr/local/rustup
COPY --from=rust /usr/local/cargo /usr/local/cargo
WORKDIR /source

# Чистая система без библиотек программы: их должен поставить сам пакет.
# Монитор здесь виртуальный.
FROM ${SYSTEM} AS check
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
 && apt-get install --yes --no-install-recommends \
      dbus-x11 fonts-inter imagemagick openbox x11-utils xauth xdotool xvfb
WORKDIR /check
