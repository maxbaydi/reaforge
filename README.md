# ReaForge

Визуальный редактор тем REAPER. Собирает свою тему без правки `rtconfig.txt` и применяет её в открытом REAPER.

Панели собираются мышью, палитра и виды меняют всю тему сразу, готовая тема включается в REAPER одной кнопкой или сохраняется файлом `.ReaperThemeZip`. С чего начать — в [руководстве](docs/guide.md), что дальше — в [плане](docs/plan.md).

## Запуск

```sh
cargo run -p editor                              # стартовый шаблон
cargo run -p editor -- "Моя тема.reaforge.json"  # свой проект
```

## Разработка

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p oracle      # сверка с настоящим REAPER, только Windows
cargo run -p release     # установщик и архив в папке dist
packaging/linux/build.sh # пакет для Linux, нужен Docker
cd apps/editor/e2e && npm install && npm test   # сценарий окна, только Windows
```

Описание модулей — в [docs](docs/README.md).

## Лицензия и авторы

GPL-3.0-or-later, текст — в [LICENSE](LICENSE).

Вычислитель WALTER и разбор служебных линий картинок созданы на основе кода [FastTrackStudio](https://github.com/FastTrackStudios/FastTrackStudio) (GPL-3.0, коммит `7453654f`).
