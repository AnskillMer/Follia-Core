<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:886f235152cf39901972929e0ff44798ee7eed64bc89c9be55639fa56f991880 -->

# Could OS

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:6d4354a3a9d5de1e29bfca0910313d823eccc9b1a94d5962e11cb465583167ef -->

Экспериментальная система Could OS на основе Redox для x86_64. Имя хоста `follia`, системный ID `follia`, пути и команды с прежним названием сохранены для совместимости.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:cd5b636266532755342bfe464e8e89a12f4254bc64b92ae6eeb6ff6bfdb418e7 -->

## Образ на основе готового Redox Desktop

Этот вариант начинает с официального Redox Desktop для x86_64 от 6 декабря 2026 года, сборка 610. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:ae0c13e9f5da1c21f047d92299f8984cd3834a5bd6f37326cff30d72e36884db -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:09f298c2c9bc76d37063320d81885f235f796c9a161d6c0ba479dd1e8a014248 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:424cec64903a706dfa0a1f8606fe305f2943e507c9b5c89d1f6a236111aa2bc0 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:ff9ad1f095669b1809ac9724c4d21c98b19807f1db52013aefc06fceb78e5da9 -->

Он сохраняет программы Redox, записывает `follia` в `/etc/hostname`, задаёт сведения о системе Could OS и обновляет экран входа, фон рабочего стола, значок меню и приветственные сообщения.

<!-- /coderabbit-ai-generated:v1 --> Для центра панели и зелёно-голубого цвета собирается собственная версия программы launcher. Текст приглашения консольного входа и загрузчик всё ещё содержат название Redox.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 --> В `/usr/lib/os-release` значение `ID` меняется с `redox-os` на `follia`, а `ID_LIKE` содержит `redox-os`; программы, которые проверяют только прежний `ID`, могут вести себя иначе.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:0863e5b143697140e26c053e13259f82e9ee85a70bfb3ab94a8b39a81f2d8fa2 -->

Нужны Linux x86_64, Git, FUSE, `zstd`, Rustup/Cargo, Clang, GNU linker, `libfuse3-dev` и QEMU с UEFI. Подготовьте инструменты и скачанный `redox_desktop_x86_64_2026-12-06_610_harddrive.img.zst`:

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:e174d7481111e3a2597aeee6ff7e51e48d7e1d701322b2af307495030cf6f76d -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:fef3343cd154ffef76fe055424062c7595d733b72a284df342c744d699a7c7e3 -->

```sh
rustup toolchain install nightly-2026-05-24 --profile minimal
rustup target add --toolchain nightly-2026-05-24 x86_64-unknown-redox
cargo install --locked redoxfs --version 0.9.1
./scripts/build-launcher --with-login /путь/к/redox_desktop_x86_64_2026-12-06_610_harddrive.img.zst could-session
./scripts/from-redox-image /путь/к/redox_desktop_x86_64_2026-12-06_610_harddrive.img.zst follia.img ./could-session
qemu-system-x86_64 -machine q35 -cpu core2duo -smp 2 -m 2048 \
  -bios /usr/share/ovmf/OVMF.fd -device qemu-xhci -device usb-mouse -net none \
  -drive file=follia.img,format=raw,if=none,id=disk0,snapshot=on \
  -device nvme,drive=disk0,serial=FOLLIA_TEST
```

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:7e2a92bb76e64b530b5efeaeecbedfb4ec2ffede84503e8fd0ea48ba8ec69cc2 -->

Скрипт сверяет SHA-256 с предоставленной суммой и не изменяет исходный архив или существующий выходной файл. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:468497ff3f82fe56093ae8adf865aca625b5bad5ee2861f4f187d249e7c9bec3 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:b8fb6141d0600c8656c0c1f6ccc8a2a314ccfd9452f0376045e18b93e021ab45 -->

Ресурсы оформления находятся в `assets/brand`; оригинальные обои и значок предоставлены пользователем. Изображения можно пересоздать командой `python3 scripts/generate-brand-assets.py` с установленным Pillow. Аргумент `--login-only` обновляет только фон входа. Если не передать третий аргумент `from-redox-image`, сохранится исходная панель Redox. Изменения панели и экрана входа находятся в `patches/orbutils/follia.patch` и применяются к OrbUtils версии `380995d3e29453dbc6e8a30b39fccf085b07f6ee`; условия лицензий находятся рядом с патчем.

С комплектом `could-session` экран входа показывает карточку Could OS, подставляет имя единственной обычной учётной записи и маскирует пароль. Нажмите Enter для входа или Tab, чтобы перейти к другой кнопке. Внизу доступны выбор раскладки и питание. Пароли и учётные записи проверяет Redox.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 --> При загрузке выберите разрешение клавишей Enter. Параметр `snapshot=on` отменяет изменения гостевой системы после завершения QEMU. Для постоянных изменений сделайте резервную копию образа и уберите `snapshot=on`. Стандартная учётная запись `user` имеет пустой пароль, `root` — пароль `password`; используйте образ для разработки в изолированной среде и смените учётные данные перед подключением к сети.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:c1a89af26594965e55d0043b31edc30371c4390d86bc9e858fac204500875c8a -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:dc200a4f2c3575550265a386e51341ccd4e9c8c699b7d0d08d6f0425a7fb94fe -->

## Live ISO Could OS

`from-redox-image` также принимает проверенный `redox_desktop_x86_64_2026-12-06_610_livedisk.iso.zst` с SHA-256 `d1bcbe86dc839716699e423484a9f626398812d5cac17f2229d4c7fdc7178364`. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:6d1a082720ea9e93fe0c68c6dea368658c62a84ac99b701a9221694b9101a088 -->

Для панели и экрана входа сначала соберите комплект `could-session` по инструкции выше, используя соответствующий harddrive-образ.

<!-- /coderabbit-ai-generated:v1 --> Затем выполните:

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:49a68c0365db44c1b5c51c4b1e43bd783842102b86853b43fe48ff1221b4a116 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:e11958594901d29b933a71f8872b100fe6c48f7f8229685f78cfcf7ca62045e1 -->

```sh
./scripts/from-redox-image redox_desktop_x86_64_2026-12-06_610_livedisk.iso.zst could-base.iso ./could-session
./scripts/build-apps --with-setup could-base.iso could-apps
./scripts/install-apps could-base.iso could-live.iso could-apps
```

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:037681ddabb2cab75b71297ad79e375757cc1776cd6eb453c26c71ea7d0286a0 -->

Live ISO можно использовать для пробного запуска. Чтобы собрать вариант с нативным мастером Could OS и проверить чистую установку на отдельном диске в QEMU, следуйте [руководству по установке](docs/installation.md). Установка на физический диск пока не проверена.

<!-- /coderabbit-ai-generated:v1 -->

## Приложения Could OS

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d19de64849019f769a71d88142d9ea49943116b1b1cffa59c81c696da69ea553 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:3f97822b4032047e8b7b7b60ebb9886282fa3fd6edf1df97b5f1a7575e9c6ae1 -->

В экспериментальном образе панель запускает Terminal, Settings, Files, Edit, Calculator и Media Viewer. Системный выбор приложения доступен из меню Could, Settings и Files. Возможности и сборка описаны в [руководстве по приложениям](docs/applications.md).

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:59b6c72a0d97a8c267dc7939c2a59a33ffb5d3121145a3215ac5de5f4c0167e2 -->

Светлое меню приложений открывается значком Could на панели. Начните печатать, чтобы найти приложение по названию или категории; используйте стрелки и Enter для запуска, Esc — для закрытия. В Could Files слева находятся существующие папки пользователя, а справа — список с типами элементов. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:93461bacad622ef987c12c89f25b1756ddad3b3982a09816c3c0da20b13d5093 -->

В узком окне боковая панель скрывается.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:b2701b5711e8dac5da2341b85ec059e55437f2e50a454042326d3af265ec14f4 -->

Справа на панели находится системный трей. Откройте нужный раздел кнопкой на панели или вкладкой во всплывающем окне. Esc закрывает окно.

- **Apps** показывает работающие процессы, запущенные через панель. Несколько экземпляров одного приложения показаны одной строкой.
- **Inbox** хранит до 20 уведомлений панели за текущую сессию, включая ошибки запуска, смену раскладки и результат проверки релизов.
- **Updates** запрашивает ленту опубликованных релизов Could OS по HTTPS. Кнопка показывает последний опубликованный тег, включая предварительные релизы. Установка пакетов и сравнение с локальным образом в этот режим не входят.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d496dd89aa0e2875b888ad70d0208c4fe76891a0c8b6561196814d20718bb13a -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:7f7d1cf4e7e254a141b48112986f2d7f44ae0bca86f809b29b1746bee79bfbb1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:af3e8075eccc3af18e4cf36512b69caf3a073b294b9efc932386203fa84a9ab2 -->

- **Keys** показывает текущую раскладку клавиатуры (например, EN или FR). Кнопка меняется после того, как экран входа подтвердит применение раскладки через `inputd`. Для переключения из трея нужен комплект `could-session` из двух компонентов. Доступные раскладки определяет Redox.

Вкладка System также содержит выбор [языка панели и меню](docs/languages.md). Дополнительные языки устанавливаются из сети отдельно от раскладки.

<!-- /coderabbit-ai-generated:v1 -->
- **System** показывает время и дату UTC, сетевой адрес, состояние Bluetooth и громкость, когда Redox предоставляет данные. Батарея отображается только при обнаружении ACPI устройства. Заряд батареи и подключение устройств Bluetooth в этом режиме недоступны. Наличие IP-адреса не подтверждает доступ в интернет.

<!-- /coderabbit-ai-generated:v1 -->

На узком экране кнопки доступны во вкладках окна, которое открывается нажатием на часы.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d97a04a8bd6f0fcf29caf7c80417fe433180347fd7651c8cbd0dbc050cc04147 -->

Files пока предназначен для навигации и открытия файлов. Edit поддерживает поиск, отмену и повтор действий. Для существующих образов режим `--upgrade` создаёт отдельную копию с новыми приложениями. Штатные бинарные файлы Redox и прежние описания меню сохраняются.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:46ec876da572bc566c2759b46b47fc9fc729eeec02717fcda97b89a1f3c59607 -->

Для сборки нужен подготовленный образ Could OS, созданный `from-redox-image` с launcher, и инструменты из раздела выше.

<!-- /coderabbit-ai-generated:v1 --> На Linux выполните:

```sh
./scripts/build-apps follia.img follia-apps
./scripts/install-apps follia.img follia-with-apps.img follia-apps
```

Скрипты не изменяют исходный образ и отказываются перезаписывать готовый результат. `build-apps` получает библиотеки из копии образа и собирает приложения с Rust nightly от 24 мая 2026 года.

## Сборка из исходников

<!-- /coderabbit-ai-generated:v1 -->


<!-- /coderabbit-ai-generated:v1 -->
Нужен Linux x86_64 с Git, Make, Podman, FUSE, Rust/Cargo и QEMU с UEFI. Установите зависимости по [инструкции Redox](https://doc.redox-os.org/book/podman-build.html). Для первого образа также необходим доступ к серверу пакетов и инструментов Redox. Сборка может занять много времени и места на диске.

```sh
./scripts/follia prepare
./scripts/follia build
./scripts/follia run
```

`prepare` получает исходники системы сборки Redox в `work/redox` и использует ревизию `be3657b38b7a6b0115af405e5229d6ad55c49269`. `build` создаёт диск `work/redox/build/x86_64/my_follia/harddrive.img`; `run` запускает его в QEMU с программной виртуализацией и при необходимости тоже запускает сборку. Команды используют двоичные пакеты Redox. Ревизии отдельных компонентов и содержимое сервера пакетов не закреплены, поэтому одинаковый результат сборок пока не гарантирован.

Редактируйте [конфигурацию](config/follia.toml), чтобы менять состав или файлы системы, затем снова запустите сборку. Каталог `work/` содержит локальные исходники, кэш и образ и не включается в Git. Команды Redox могут пересоздать образ; сохраняйте нужные данные из виртуальной машины отдельно.

Конфигурация унаследована от Redox: для `root` задан пароль `password`, у пользователя `user` пароль пустой. Используйте образ только для разработки в изолированной среде и смените учётные данные перед подключением к сети.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:7da378ae32036b2d714e90da5d1b9c7e2d874a9a81883f1b906d16e08dddc001 -->

## Драйверы и оборудование

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:c4a9453be3dee6db27de80144c190408b93bd526f7f601c23fa0a820cf35fa45 -->

[Что проверено и как подобрать драйверы](docs/hardware.md): профили ввода PS/2 и USB в QEMU, состояние интерфейсов и сбор сведений о контроллерах из Linux.

## Лицензии и источники

[Происхождение и лицензии компонентов](docs/licensing.md).

<!-- /coderabbit-ai-generated:v1 -->

## Источники

<!-- /coderabbit-ai-generated:v1 -->

- [Система сборки Redox](https://gitlab.redox-os.org/redox-os/redox)
- [Конфигурация образа Redox](https://doc.redox-os.org/book/configuration-settings.html#filesystem-configuration)
