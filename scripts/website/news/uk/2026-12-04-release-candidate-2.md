---
title: MyTerm 0.1.0-rc.2: власні мітки середовищ і зміна паролів
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: RC2: власні мітки середовищ, Change і Forget для збережених паролів, суворіший захист вставлення на PROD і виправлення RDP. На macOS підписано й нотаризовано.
source: 83979e32926c
---

[MyTerm v0.1.0-rc.2](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) опубліковано на GitHub 4 грудня 2026 р., за кілька секунд до RC3. Це RC1 ([новина](/news/release-candidate-1)) плюс усе, що злито 3 грудня; докладно про це розповідає наша публікація [Після RC1](/news/since-rc1-labels-and-password-changes). Це досі попередній випуск (pre-release): стабільної версії ще немає. Якщо ви встановлюєте MyTerm сьогодні, беріть [RC3](/news/release-candidate-3): у ньому виправлено відомі проблеми, перелічені нижче.

## Завантаження й перевірка

На [сторінці релізу](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) є `.dmg` і `.zip` для Mac з Apple silicon, `.msi` і портативний `.zip` для Windows x64, а також `.deb`, `.rpm`, AppImage і `.tar.gz` для Linux x64. Застосунок для Mac підписано нашим Developer ID і нотаризовано Apple. Файли для Windows і Linux ще не мають підпису коду, тому перед першим запуском Windows SmartScreen показує попередження. Звіряйте кожен файл із `SHA256SUMS`, наприклад командою `shasum -a 256 -c SHA256SUMS --ignore-missing`; [як перевірити завантаження](/articles/is-MyTerm-safe-to-install).

## Додано

### Власні мітки середовищ

Команди називають середовища по-різному: DEV, QA, UAT, назва замовника. **Settings → Hosts → Environment labels** тепер приймає ваші власні мітки, кожну з власним кольором і перемикачем **production-like**. Мітка «як продакшн» отримує всі запобіжники PROD: захист вставлення, жодного автоматичного перепідключення та смугу PROD, тож робоча мережа замовника захищена так само, як ваш власний продакшн ([#105](https://github.com/smodugno/MyTerm/pull/105)). Як працює позначення PROD, описано в [моделі безпеки](/docs/security).

### Change і Forget для збереженого пароля

Паролі змінюються. **Change password…** і **Forget password** у редакторі сесії оновлюють або видаляють пароль у сховищі ключів ОС, не видаляючи саму сесію ([#101](https://github.com/smodugno/MyTerm/pull/101)).

### Option as Meta і Alt as Meta

Для Emacs і переходу між словами в оболонці: ліва, права або обидві клавіші Option на macOS, Alt у Windows і Linux; типово вимкнено ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Виправлено

- **Захист вставлення на PROD:** одна команда, що закінчувалася розривом рядка, на PROD виконувалася одразу. Тепер перед будь-яким вставленням із розривом рядка з’являється запитання ([#102](https://github.com/smodugno/MyTerm/pull/102)).
- **Remember this password** працює після помилки в паролі ([#101](https://github.com/smodugno/MyTerm/pull/101)).
- **RDP:** робочий стіл більше не стає чорним після зміни розміру ([#97](https://github.com/smodugno/MyTerm/pull/97)), великі файли через буфер обміну надходять із показом поступу ([#103](https://github.com/smodugno/MyTerm/pull/103)), а імена користувачів із пробілами працюють ([#117](https://github.com/smodugno/MyTerm/pull/117)).
- **Shift+F10** доходить до програми в терміналі ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Покращено

- **Cmd-клацання** по звичайній вебадресі спершу питає, чи відкривати її; **Enter** відкриває єдиний хост, що лишився після фільтра, якщо тільки це не PROD; **Move Tab Left** і **Right** у меню Window на macOS ([#106](https://github.com/smodugno/MyTerm/pull/106)).
- Вікно About показує новий значок ([#110](https://github.com/smodugno/MyTerm/pull/110)).

## Відомі проблеми, виправлені в RC3

- У деяких оболонках вкладка локальної оболонки могла закритися без запитання, хоча в ній працювала програма ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- На PROD одне натискання Reconnect знову підключало сесію після обриву з’єднання ([#124](https://github.com/smodugno/MyTerm/pull/124)).
- У новій сесії Tab пропускав поля імені користувача й порту ([#128](https://github.com/smodugno/MyTerm/pull/128)).

## Ще не перевірено

- RC1 і RC2 перевіряли вручну на macOS; саме ці перевірки знайшли проблеми, наведені вище. У Windows файли встановлює й запускає CI; вручну RC2 там ніхто не тестував.
- Пакети RC2 для Linux вручну на робочому столі.
- Великі файли через буфер обміну RDP із сервером Windows.
- Сповіщення про оновлення з RC1 до RC2.

Запитання чи проблеми? Розкажіть нам у [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
