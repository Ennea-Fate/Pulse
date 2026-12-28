# Contributing to Pulse · Участие в разработке

Read the [community rules](CODE_OF_CONDUCT.md) and [build guide](docs/en/build.md). Reproduce bugs using synthetic fixtures. For larger changes, discuss scope first. Submit a focused pull request with the observed behavior, expected result, tests run and any known gaps.

- Check both languages, themes and scale extremes for UI changes.
- Preserve missing-field behavior for optional router data. Update fixtures and contracts together. Keep router scripts in LF format.
- Update the [changelog](CHANGELOG.md) for user-visible changes and [notices](THIRD_PARTY.md) for dependency changes. Review files and screenshots for private data. Follow the [security policy](SECURITY.md) for vulnerabilities.

Соблюдайте [правила общения](CODE_OF_CONDUCT.md). Крупные изменения сначала обсудите. В запросе на включение изменений опишите проблему, результат, выполненные проверки и известные ограничения. [Краткая инструкция по сборке](docs/ru/build.md)

## Сборка для Windows x64

Понадобятся PowerShell, стабильный Rust для Windows x64 с линкером, Python 3.10 или новее и пакет Lupa для тестов Lua. Удобно установить зависимости в отдельное окружение вне каталога исходников. Из корня проекта выполните команды в PowerShell.

```powershell
python -m pip install lupa==2.9
cargo fmt --check
./BUILD.ps1
```

Закройте экземпляр Pulse из каталога сборки перед заменой его файлов. При заполненном кэше Cargo используйте `./BUILD.ps1 -Offline`. Скрипт проверяет исходники, выполняет тесты Python и Rust, собирает приложение, встраивает значок и проверяет состав архивов. Результаты для 1.0 находятся в `dist/1.0`.

Для установщика понадобится Inno Setup с русским языковым файлом. Версия 6.7.4 использовалась для сборки. Если `ISCC.exe` доступен в PATH, выполните `./BUILD.ps1 -Installer`. Иначе передайте параметр `-Iscc` с полным путём к компилятору. Проверяйте JSON обновления и установщик из одной сборки.

## Проверка без роутера

1. Для автономной демонстрации закройте Pulse через трей и запустите `./dist/1.0/Pulse.exe --demo`. Не сохраняйте настройки, если хотите оставить текущий профиль. F2 и F3 включают и отменяют сценарии сбоя.
2. Для проверки чтения API после сборки выполните `python -B tools/preview.py`. Понадобится Windows PowerShell. Локальный стенд использует временный профиль с синтетическими данными. Для завершения выберите «Выход» в трее.
3. Для ручной проверки мастера запустите `python -B tools/controller_fixture.py --extended`. Используйте выведенные локальный адрес и временный ключ адаптера. Остановите стенд сочетанием Ctrl+C. Подключение через обычный мастер заменяет сохранённый профиль, поэтому используйте отдельное тестовое окружение.

## Как подготовить изменение

- Опишите наблюдаемую проблему, способ воспроизведения и ожидаемый результат. Для исправления ошибки добавьте проверку, воспроизводящую её на синтетических данных.
- Для интерфейса проверьте русский и английский языки, обе темы и крайние масштабы. Убедитесь, что текст и элементы управления помещаются.
- При изменении API проверьте базовый и расширенный режимы и отсутствие необязательных полей. Согласуйте [контракт](ARCHITECTURE.md), тесты и [документацию адаптера](OPENWRT.md). Сохраняйте скрипты OpenWrt с окончаниями строк LF.
- При добавлении зависимости обновите [уведомления о сторонних компонентах](THIRD_PARTY.md). Отметьте видимые изменения в [истории версий](CHANGELOG.md).
- Проверьте состав файлов вручную. Не включайте рабочие профили, адреса вашей сети, ключи, журналы, персональные снимки экрана или каталоги сборки. Автоматический аудит ищет известные признаки утечек и не заменяет проверку человеком. См. [SECURITY.md](SECURITY.md).

## Проверка установки и подпись

После сборки с параметром `-Installer` запустите `./tools/test_install.ps1 -Iscc target/inno/ISCC.exe` с путём к своему компилятору. Тест использует отдельный идентификатор приложения и каталог внутри target. Для проверки обычной установки используйте отдельную Windows.

Подпись включается только явно. Для этого нужны SignTool из Windows SDK, действующий сертификат подписи кода с закрытым ключом в хранилище текущего пользователя и адрес службы меток времени. Не храните закрытый ключ в проекте.

```powershell
./BUILD.ps1 -Installer -SignThumbprint $thumbprint -TimestampUrl $timestampUrl -SignTool $signTool
```

Сборка проверяет подписи и метки времени клиента и установщика перед упаковкой. Без параметров подписи получаются неподписанные локальные файлы. Контрольные суммы находятся в SHA256SUMS.txt.

[Документация Microsoft SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool) · [Настройка подписи Inno Setup](https://jrsoftware.org/ishelp/topic_setup_signtool.htm)


The SSH dependency requires a native C compiler for ring. For Windows GNU builds provide GCC and GNU binutils including as and dlltool on PATH. An MSVC build requires the C++ build tools and Windows SDK.
