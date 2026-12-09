<!-- coderabbit-ai-generated:v1 -->

# Обход ошибки запуска при отсутствии данных о кэше

Экспериментальный патч `patches/kernel/cache-topology.patch` предназначен для ядра Redox ревизии `85743b656f69ced98f0236d08f284ef12f2620ab`. Если CPUID не предоставляет данные о кэше L2 или L3, инициализация топологии возвращает `EOPNOTSUPP`, как уже происходит при других неподдерживаемых данных CPUID. Вызывающий код продолжает загрузку без топологии кэшей. Если данные обоих уровней доступны, прежнее вычисление сохраняется. Патч не заявляет поддержку конкретного процессора.

Сборка с `nightly-2026-05-24`, компонентом `rust-src`, NASM, GNU objcopy и Make проверена в Ubuntu x86_64:

```sh
git clone https://github.com/redox-os/kernel.git redox-kernel
git -C redox-kernel checkout --detach 85743b656f69ced98f0236d08f284ef12f2620ab
git -C redox-kernel apply "$(pwd)/patches/kernel/cache-topology.patch"
rustup toolchain install nightly-2026-05-24 --profile minimal
rustup component add --toolchain nightly-2026-05-24 rust-src
RUSTUP_TOOLCHAIN=nightly-2026-05-24 make -C redox-kernel ARCH=x86_64 BUILD="$(pwd)/kernel-build" OBJCOPY=objcopy
```

В результате получается `kernel-build/kernel`. Оригинальное ядро ISO и несменённое ядро, собранное из этой ревизии, имели разные контрольные суммы; точная ревизия исходников оригинального бинарного файла не подтверждена. Для экспериментального образа заменён только `/usr/lib/boot/kernel` в копии Live ISO через `redoxfs` 0.9.1; исходный ISO сохранён. Совместимость полученного ядра с текущим образом проверена только описанными ниже проверками и не гарантирована для других образов.

Старый ISO воспроизводил панику `cache_info.rs:37:34` с виртуальным `core2duo,l3-cache=off`. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:1a34ccf734fae4955192f5968cc273daa138fdabec83ba0f34abb32caf18fab3 -->

С исправленным ядром на той же конфигурации и на `core2duo` с L3 система дошла до графического входа. На конфигурации без L3 выполнен вход в рабочий стол.

<!-- /coderabbit-ai-generated:v1 --> Это не проверка физического оборудования, установки на диск, звука или всех функций ОС. Лицензия исходного ядра находится в `patches/kernel/LICENSE-MIT`.
