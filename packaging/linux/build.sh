#!/bin/bash
# Сборка ReaForge под Linux в Docker и проверка пакета.
#
#   packaging/linux/build.sh                 # пакет, архив и проверка в Ubuntu 22.04
#   packaging/linux/build.sh ubuntu:24.04    # проверка ещё и в другой системе
#
# Проект подключается только для чтения; готовые файлы появляются в папке dist.
set -euo pipefail
# Git Bash в Windows переделал бы пути внутри контейнера.
export MSYS2_ARG_CONV_EXCL='*'

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
if command -v cygpath > /dev/null; then
  here=$(cygpath -m "$here") root=$(cygpath -m "$root")
fi
mkdir -p "$root/dist"

docker build --quiet --target build --tag reaforge-build "$here"
# Список изменений Debian требует от своих пакетов; наш — в docs.
# Собранное и скачанное остаётся в томах: следующая сборка быстрее.
docker run --rm \
  --volume "$root:/source:ro" --volume "$root/dist:/source/dist" \
  --volume reaforge-target:/target --volume reaforge-cargo:/usr/local/cargo/registry \
  reaforge-build bash -c '
    cargo test --workspace --exclude oracle --locked --quiet &&
    cargo run --package release --locked --quiet &&
    lintian --suppress-tags no-changelog --fail-on error dist/reaforge_*.deb'

for system in ubuntu:22.04 "$@"; do
  image="reaforge-check:${system//:/-}"
  docker build --quiet --target check --build-arg "SYSTEM=$system" --tag "$image" "$here"
  shots="$root/target/linux-check/${system//:/-}"
  mkdir -p "$shots"
  echo "Проверка в $system"
  docker run --rm --init --shm-size 512m \
    --volume "$root/dist:/packages:ro" --volume "$root/crates/library/assets:/themes:ro" \
    --volume "$here/check.sh:/check.sh:ro" --volume "$shots:/check" \
    "$image" bash /check.sh
done
