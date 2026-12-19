---
title: MyTerm 0.1.0-rc.2: свои метки окружений и смена паролей
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: RC2: свои метки окружений, Change и Forget для сохранённых паролей, более строгая защита вставки на PROD и исправления RDP. Для macOS подписан и нотаризован.
source: 83979e32926c
---

[MyTerm v0.1.0-rc.2](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) опубликован на GitHub 4 декабря 2026 г., за несколько секунд до RC3. Это RC1 ([новость](/news/release-candidate-1)) плюс всё, что было влито 3 декабря; подробно об этом рассказывает наша публикация [После RC1](/news/since-rc1-labels-and-password-changes). Это всё ещё пре-релиз (pre-release): стабильной версии пока нет. Если вы устанавливаете MyTerm сегодня, берите [RC3](/news/release-candidate-3): в нём исправлены известные проблемы, перечисленные ниже.

## Загрузка и проверка

На [странице релиза](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) есть `.dmg` и `.zip` для Mac с Apple silicon, `.msi` и портативный `.zip` для Windows x64, а также `.deb`, `.rpm`, AppImage и `.tar.gz` для Linux x64. Приложение для Mac подписано нашим Developer ID и нотаризовано Apple. Файлы для Windows и Linux пока не подписаны, поэтому перед первым запуском Windows SmartScreen показывает предупреждение. Сверяйте каждый файл с `SHA256SUMS`, например командой `shasum -a 256 -c SHA256SUMS --ignore-missing`; [как проверить загрузку](/articles/is-MyTerm-safe-to-install).

## Добавлено

### Свои метки окружений

Команды называют окружения по-разному: DEV, QA, UAT, имя заказчика. В **Settings → Hosts → Environment labels** теперь можно добавить свои метки, у каждой свой цвет и переключатель **production-like**. Метка «как продакшен» получает все защитные меры PROD: защиту вставки, отказ от автоматического переподключения и полосу PROD, так что боевая сеть заказчика защищена так же, как ваш собственный продакшен ([#105](https://github.com/smodugno/MyTerm/pull/105)). Как работает пометка PROD, описано в [модели безопасности](/docs/security).

### Change и Forget для сохранённого пароля

Пароли меняются. **Change password…** и **Forget password** в редакторе сессии обновляют или удаляют пароль в хранилище ключей ОС, не удаляя саму сессию ([#101](https://github.com/smodugno/MyTerm/pull/101)).

### Option as Meta и Alt as Meta

Для Emacs и перемещения по словам в оболочке: левая, правая или обе клавиши Option в macOS, Alt в Windows и Linux; по умолчанию выключено ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Исправлено

- **Защита вставки на PROD:** одна команда, заканчивающаяся переводом строки, на PROD выполнялась сразу. Теперь перед любой вставкой с переводом строки появляется вопрос ([#102](https://github.com/smodugno/MyTerm/pull/102)).
- **Remember this password** работает после опечатки ([#101](https://github.com/smodugno/MyTerm/pull/101)).
- **RDP:** рабочий стол больше не становится чёрным после изменения размера ([#97](https://github.com/smodugno/MyTerm/pull/97)), большие файлы через буфер обмена доходят с индикатором прогресса ([#103](https://github.com/smodugno/MyTerm/pull/103)), а имена пользователей с пробелами работают ([#117](https://github.com/smodugno/MyTerm/pull/117)).
- **Shift+F10** доходит до программы в терминале ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Улучшено

- **Cmd-щелчок** по обычному веб-адресу сначала спрашивает, открывать ли его; **Enter** открывает единственный хост, оставшийся после фильтра, если только это не PROD; **Move Tab Left** и **Right** в меню Window в macOS ([#106](https://github.com/smodugno/MyTerm/pull/106)).
- Окно About показывает новый значок ([#110](https://github.com/smodugno/MyTerm/pull/110)).

## Известные проблемы, исправленные в RC3

- В некоторых оболочках вкладка локальной оболочки могла закрыться без вопроса, хотя в ней работала программа ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- На PROD одно нажатие Reconnect снова подключало сессию после обрыва соединения ([#124](https://github.com/smodugno/MyTerm/pull/124)).
- В новой сессии Tab пропускал поля имени пользователя и порта ([#128](https://github.com/smodugno/MyTerm/pull/128)).

## Ещё не проверено

- RC1 и RC2 проверялись вручную на macOS; именно эти проверки нашли перечисленные выше проблемы. В Windows файлы устанавливает и запускает CI; вручную RC2 там никто не тестировал.
- Пакеты RC2 для Linux вручную на рабочем столе.
- Большие файлы через буфер обмена RDP с сервером Windows.
- Уведомление об обновлении с RC1 на RC2.

Вопросы или проблемы? Расскажите нам в [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
