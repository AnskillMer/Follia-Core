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

```sh
rustup toolchain install nightly-2026-05-24 --profile minimal
rustup target add --toolchain nightly-2026-05-24 x86_64-unknown-redox
cargo install --locked redoxfs --version 0.9.1
./scripts/build-launcher /путь/к/redox_desktop_x86_64_2026-12-06_610_harddrive.img.zst follia-launcher
./scripts/from-redox-image /путь/к/redox_desktop_x86_64_2026-12-06_610_harddrive.img.zst follia.img ./follia-launcher
qemu-system-x86_64 -machine q35 -cpu core2duo -smp 2 -m 2048 \
  -bios /usr/share/ovmf/OVMF.fd -device qemu-xhci -device usb-mouse -net none \
  -drive file=follia.img,format=raw,if=none,id=disk0,snapshot=on \
  -device nvme,drive=disk0,serial=FOLLIA_TEST
```

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:7e2a92bb76e64b530b5efeaeecbedfb4ec2ffede84503e8fd0ea48ba8ec69cc2 -->

Скрипт сверяет SHA-256 с предоставленной суммой и не изменяет исходный архив или существующий выходной файл. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:468497ff3f82fe56093ae8adf865aca625b5bad5ee2861f4f187d249e7c9bec3 -->

Ресурсы оформления находятся в `assets/brand`; оригинальные обои и значок предоставлены пользователем. Изображения можно пересоздать командой `python3 scripts/generate-brand-assets.py` с установленными Pillow и шрифтом DejaVu Sans; скрипт перезаписывает три производных изображения. Если не передать третий аргумент `from-redox-image`, сохранится исходная панель Redox. Изменения панели находятся в `patches/orbutils/follia.patch` и применяются к OrbUtils версии `380995d3e29453dbc6e8a30b39fccf085b07f6ee`; условия лицензий находятся рядом с патчем.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 --> При загрузке выберите разрешение клавишей Enter. Параметр `snapshot=on` отменяет изменения гостевой системы после завершения QEMU. Для постоянных изменений сделайте резервную копию образа и уберите `snapshot=on`. Стандартная учётная запись `user` имеет пустой пароль, `root` — пароль `password`; используйте образ для разработки в изолированной среде и смените учётные данные перед подключением к сети.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:c1a89af26594965e55d0043b31edc30371c4390d86bc9e858fac204500875c8a -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:dc200a4f2c3575550265a386e51341ccd4e9c8c699b7d0d08d6f0425a7fb94fe -->

## Live ISO Could OS

`from-redox-image` также принимает проверенный `redox_desktop_x86_64_2026-12-06_610_livedisk.iso.zst` с SHA-256 `d1bcbe86dc839716699e423484a9f626398812d5cac17f2229d4c7fdc7178364`. Для панели сначала соберите `follia-launcher` по инструкции выше, используя соответствующий harddrive-образ. Затем выполните:

```sh
./scripts/from-redox-image redox_desktop_x86_64_2026-12-06_610_livedisk.iso.zst could-base.iso ./follia-launcher
./scripts/build-apps could-base.iso could-apps
./scripts/install-apps could-base.iso could-live.iso could-apps
```

Live ISO создан на базе Redox и предназначен для пробного запуска. Совместимость с конкретным компьютером и установка на реальный диск не проверены; целевой диск при установке может быть полностью очищен.

## Приложения Could OS

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d19de64849019f769a71d88142d9ea49943116b1b1cffa59c81c696da69ea553 -->

В экспериментальном образе панель запускает Could Files и Could Edit.

<!-- /coderabbit-ai-generated:v1 --> Files показывает папки, историю переходов и скрытые файлы; выбранный файл открывается в Edit. Edit создаёт, открывает и сохраняет текст UTF-8 до 1 МиБ, предупреждает о несохранённых изменениях и проверяет содержимое файла перед перезаписью. При выборе нового имени сохранение не перезаписывает существующий файл. Синхронные изменения другим приложением всё же могут произойти между проверкой и заменой файла: храните резервные копии важных документов.

Это первые версии: операции копирования, удаления и переименования в Files пока отсутствуют; Edit ещё не поддерживает выбор текста и отмену действий. COSMIC Files и COSMIC Edit остаются в образе и доступны через `/usr/bin/cosmic-files` и `/usr/bin/cosmic-edit`; их прежние описания для панели сохранены в `/usr/share/follia/legacy-apps/`. Остальные приложения Redox сохранены.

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
