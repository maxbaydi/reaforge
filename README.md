# ReaForge

Визуальный редактор тем REAPER. Собирает свою тему без правки `rtconfig.txt` и применяет её в открытом REAPER.

**Состояние:** готовы расчёт раскладки, файлы темы и связь с REAPER. Самого редактора пока нет — см. [план](docs/plan.md).

## Разработка

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p oracle      # сверка с настоящим REAPER, только Windows
```

Описание модулей — в [docs](docs/README.md).

## Лицензия и авторы

GPL-3.0-or-later, текст — в [LICENSE](LICENSE).

Вычислитель WALTER, разбор служебных линий картинок и таблицы ключей цветов созданы на основе кода [FastTrackStudio](https://github.com/FastTrackStudios/FastTrackStudio) (GPL-3.0, коммит `7453654f`).
