<!-- coderabbit-ai-generated:v1 -->

# Происхождение и лицензии компонентов

Could OS использует части Redox и сторонние программы с разными лицензиями. Это описание известных компонентов репозитория, а не полный перечень условий распространения готового образа.

| Компонент | Источник и условия |
| --- | --- |
| Конфигурация и система сборки Redox | Ревизия `be3657b38b7a6b0115af405e5229d6ad55c49269`; текст лицензии MIT и уведомление об авторском праве сохранены в [`licenses/redox-build-MIT.txt`](../licenses/redox-build-MIT.txt). |
| Изменение ядра | Патч [`patches/kernel/cache-topology.patch`](../patches/kernel/cache-topology.patch) к [ядру Redox](https://github.com/redox-os/kernel/tree/85743b656f69ced98f0236d08f284ef12f2620ab) ревизии `85743b656f69ced98f0236d08f284ef12f2620ab`; уведомление и текст MIT находятся в [`patches/kernel/LICENSE-MIT`](../patches/kernel/LICENSE-MIT). |
| Изменение панели OrbUtils | Патч [`patches/orbutils/follia.patch`](../patches/orbutils/follia.patch) к [OrbUtils](https://github.com/redox-os/orbutils/tree/380995d3e29453dbc6e8a30b39fccf085b07f6ee) ревизии `380995d3e29453dbc6e8a30b39fccf085b07f6ee`. Исходный проект указывает MIT для своего кода и GPL-3.0 для OrbUtils в целом из-за зависимостей. Оба текста сохранены в [`patches/orbutils/`](../patches/orbutils/). |

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:2382064a9462acc2639597db1123f82708ba4c6b130ef351fac9d6fccadac820 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:6f4956878980332956e275fd530130d45e5c1ace917346a9a7f6f830a0b0bde7 -->

Команды сборки панели и экрана входа находятся в [`scripts/build-launcher`](../scripts/build-launcher). Исходники изменений обоих компонентов, включая канал выбора раскладки, входят в патч OrbUtils; Cargo.lock и лицензионные тексты не менялись.

Пейзаж Morning Tide генерируется скриптом `scripts/generate-brand-assets.py`. Элементы экрана входа рисуются кодом OrbUtils. Оформление не требует новых шрифтов, сторонних значков или зависимостей образа.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 --> Информация о сборке ядра — в [kernel-cache-fix.md](kernel-cache-fix.md). Эти ссылки и сохранённые лицензии не устанавливают автоматически права на остальные пакеты.

В готовом исходном образе Redox Desktop присутствуют десятки отдельных пакетов, включая программы GNU и другие компоненты под различными лицензиями. Список установленных пакетов в образе содержит хеши, но не позволяет установить точные версии исходников и полные условия для всех бинарных файлов. До проверки соответствующих исходников, уведомлений и способов их предоставления этот проект не публикует эти бинарные образы в релизе.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:9ec74884fd909bdca0f4339b15d76f29a24a52644489ac9820c832271a35c773 -->

## Панель и Could Files

Для нового оформления используются существующие значки приложений из образа; значки папок и файлов в Could Files рисуются кодом. <!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:6d2bd5050cac965e5f0164c0f97159beed98a39d9b6da04881fdc79c4760ff6e -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:c2c21fe14dc2b51a1b2fe5f25e1c959ebb15cd18eafab517895c7891ab5158b8 -->

Значки системного трея рисуются кодом; для новых разделов не добавлены изображения и зависимости Cargo. Панель вызывает `inputd` и `curl` из уже установленного образа; эти бинарные файлы и их лицензии следует учитывать при проверке полного комплекта образа.

<!-- /coderabbit-ai-generated:v1 --> Скриншоты, изображения и значки из визуальных примеров не входят в проект.

<!-- /coderabbit-ai-generated:v1 -->

- **OrbClient** — MIT. Панель использует 0.4.4, приложения Could — 0.4.6. [Текст лицензии](../licenses/orbclient-MIT.txt) одинаков для обеих версий.
- **OrbFont** — MIT. Панель и приложения используют 0.4.0. [Текст лицензии](../licenses/orbfont-MIT.txt).
- **OrbUtils** — точную ревизию и оба текста лицензий см. в таблице выше. Для следующего выпуска исходников панели подготовьте архив из этой ревизии с актуальным патчем, Cargo.lock и обоими текстами лицензий; укажите контрольную сумму архива.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:b732652054e1d7d158cae6a638a4df9593dc5000519a286be95a9c03c4c121bd -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5053b00c813d8ab47fd9989ecbb22c81d6cb25d2003d79532309964a2cefa674 -->

Мастер Could OS использует [Redox Installer 0.2.43](https://github.com/redox-os/installer/tree/16d39fe1f20f15fc97fa3aaa216ac7e449637d41) под [MIT](../licenses/redox-installer-MIT.txt). Ревизии Installer и патча ring, а также версии зависимостей закреплены в `apps/could-setup/Cargo.lock`. Перед распространением бинарного образа с мастером проверьте лицензии всего этого графа вместе с остальными компонентами образа.

Тексты пакетов панели в `languages/ui-v1/` подготовлены CodeRabbit Agent; для них не копировались переводы Linux-дистрибутивов. Загрузчик использует уже присутствующие в образе `curl` и `sha256sum`; условия этих программ следует учитывать при выпуске образа.

<!-- /coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:10c4ab3204665ba444d899b5710e34debd6643b5488dec760f8af2953f254c5e -->

- **Terminal** использует [OrbTerm 0.3.6, ревизия 5cc7a2d](https://github.com/redox-os/orbterm/tree/5cc7a2d8a50c3aeae4196a7b5661b5e36a23b0bb) под [MIT](../patches/orbterm/LICENSE-MIT). Изменения Could OS находятся рядом с лицензией; библиотека Ransid 0.5.0 также под [MIT](../licenses/ransid-MIT.txt).
- **Media Viewer** использует `image` 0.25.10 под [MIT](../licenses/image-MIT.txt) или [Apache-2.0](../licenses/image-Apache-2.0.txt). Версии графа зависимостей закреплены в `apps/follia-suite/Cargo.lock`. Значки новых приложений нарисованы для Could OS.

Эти сведения относятся к прямым зависимостям, которые используются в изменённом интерфейсе. Для публикации ISO или IMG отдельно нужен список фактически включённых программ, библиотек, шрифтов и значков с их версиями, лицензиями и соответствующими исходниками там, где они требуются.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

Лицензию собственного кода и материалов Could OS выбирает владелец проекта. Условия сторонних компонентов сохраняются независимо от этого выбора.


<!-- /coderabbit-ai-generated:v1 -->
