# Сборка из исходников

[Pulse](../../README.ru.md) · [English](../en/build.md)

Нужны Windows x64, PowerShell, Python 3.10+ и стабильный Rust x64 с rustfmt и Clippy. Для MSVC установите C++ Build Tools и Windows SDK. Для GNU добавьте в PATH GCC и binutils, включая `as` и `dlltool`. Зависимость SSH требует компилятора нативного кода.

Из корня проекта выполните команды. Желательно использовать отдельное окружение Python вне каталога исходников.

```powershell
python -m pip install lupa==2.9
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
./BUILD.ps1
```

Скрипт запускает тесты Python, Lua и Rust и проверки исходников, затем упаковывает клиент с ресурсами Windows. В `dist/1.0/` появятся `Pulse.exe`, архивы ZIP и контрольные суммы. При заполненном кэше Cargo доступен `-Offline`. Для просмотра закройте другие экземпляры Pulse и запустите `./dist/1.0/Pulse.exe --demo` без сохранения изменений.

Для установщика и описания обновления установите Inno Setup 6 с поддержкой русского языка и выполните `./BUILD.ps1 -Installer`. При необходимости передайте полный путь к компилятору через `-Iscc`. По умолчанию локальные сборки не подписаны. [Участие в разработке](../../CONTRIBUTING.md)
