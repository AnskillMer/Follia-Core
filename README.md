<!-- coderabbit-ai-generated:v1 -->

# Follia OS

Начальная конфигурация дистрибутива на основе Redox OS для x86_64. Она наследует минимальную консольную систему Redox и задаёт имя хоста `follia` и сведения о системе Follia OS. Это экспериментальная основа, а не готовый выпуск.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:cd5b636266532755342bfe464e8e89a12f4254bc64b92ae6eeb6ff6bfdb418e7 -->

## Образ на основе готового Redox Desktop

Этот вариант начинает с официального Redox Desktop для x86_64 от 6 декабря 2026 года, сборка 610. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:ae0c13e9f5da1c21f047d92299f8984cd3834a5bd6f37326cff30d72e36884db -->

Он сохраняет программы и интерфейс Redox, записывает `follia` в `/etc/hostname` и меняет сведения о системе на Follia OS. Текст приглашения входа и оформление по-прежнему относятся к Redox.

<!-- /coderabbit-ai-generated:v1 --> В `/usr/lib/os-release` значение `ID` меняется с `redox-os` на `follia`, а `ID_LIKE` содержит `redox-os`; программы, которые проверяют только прежний `ID`, могут вести себя иначе.

Нужны Linux, FUSE, `zstd`, Rust/Cargo, `libfuse3-dev` и QEMU с UEFI. Установите RedoxFS, затем передайте скрипту скачанный `redox_desktop_x86_64_2026-12-06_610_harddrive.img.zst` и путь для нового образа:

```sh
cargo install --locked redoxfs --version 0.9.1
./scripts/from-redox-image /путь/к/redox_desktop_x86_64_2026-12-06_610_harddrive.img.zst follia.img
qemu-system-x86_64 -machine q35 -cpu core2duo -smp 2 -m 2048 \
  -bios /usr/share/ovmf/OVMF.fd -device qemu-xhci -net none \
  -drive file=follia.img,format=raw,if=none,id=disk0,snapshot=on \
  -device nvme,drive=disk0,serial=FOLLIA_TEST
```

Скрипт сверяет SHA-256 с предоставленной суммой и не изменяет исходный архив или существующий выходной файл. При загрузке выберите разрешение клавишей Enter. Параметр `snapshot=on` отменяет изменения гостевой системы после завершения QEMU. Для постоянных изменений сделайте резервную копию образа и уберите `snapshot=on`. Стандартная учётная запись `user` имеет пустой пароль, `root` — пароль `password`; используйте образ для разработки в изолированной среде и смените учётные данные перед подключением к сети.

## Сборка из исходников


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

## Источники

- [Система сборки Redox](https://gitlab.redox-os.org/redox-os/redox)
- [Конфигурация образа Redox](https://doc.redox-os.org/book/configuration-settings.html#filesystem-configuration)
