---
title: MyTerm у Windows тепер можна встановити через Scoop
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: MyTerm має власний бакет Scoop: дві команди встановлюють реліз-кандидат у Windows, завантаження перевіряється, а дані зберігаються під час оновлень.
source: e53cd93dee50
---

Від 4 грудня 2026 р. MyTerm має власний бакет [Scoop](https://scoop.sh/) — [smodugno/scoop-bucket](https://github.com/smodugno/scoop-bucket). Якщо ви вже користуєтеся Scoop у Windows, поточний реліз-кандидат встановлюється двома командами в PowerShell:

```
scoop bucket add MyTerm https://github.com/smodugno/scoop-bucket
scoop install MyTerm/MyTerm-rc
```

## Додано

- **Пакет `MyTerm-rc`.** Це портативний `.zip` із [GitHub Releases](https://github.com/smodugno/MyTerm/releases), який Scoop сам розпаковує й додає ярлик до меню «Пуск». Права адміністратора не потрібні. Реліз-кандидати ще не підписані.
- **Перевірка завантаження.** Scoop звіряє файл із SHA-256, опублікованим разом із релізом, і відмовляється від нього, якщо вони не збігаються.
- **Дані переживають оновлення.** Налаштування, сесії, журнали й довірені SSH-хости лежать у папці persist самого Scoop, `~\scoop\persist\MyTerm-rc\data`, тож залишаються на місці після оновлення й перевстановлення. `scoop uninstall --purge MyTerm-rc` видаляє і їх. Збережені паролі, як і раніше, зберігаються в диспетчері облікових даних Windows.
- **Нові релізи з’являються самі.** Бакет що чотири години перевіряє GitHub Releases і підхоплює новий реліз-кандидат без нічиєї участі.
- **MyTerm знає, що його встановив Scoop.** Починаючи з наступного реліз-кандидата така копія більше не замінює власні файли, коли її перевірка оновлень знаходить нову версію. Натомість сторінка Updates показує команду: `scoop update MyTerm-rc`. Так версія, яку запам’ятав Scoop, залишається правильною. А поки що, у 0.1.0-rc.5, оновлюйтеся цією командою, а не із самого застосунку.

Подробиці — на [сторінці завантаження для Windows](/download-windows) і в документі [«Де MyTerm зберігає ваші дані»](https://github.com/smodugno/MyTerm/blob/main/docs/user/DATA_LOCATIONS.md) (англійською).

## Виправлено

У цьому дописі нічого.

## Не перевірено

- Встановлення проходить на раннері `windows-latest` у GitHub Actions, у [перевірках](https://github.com/smodugno/scoop-bucket/actions) самого бакета. Вручну на настільній Windows 10 чи 11 його ще ніхто не пробував.
- Те, як MyTerm розпізнає встановлення через Scoop, покрито автоматичними тестами структури папок, але ще не запуском усередині справжнього встановлення Scoop.

Якщо спробуєте, розкажіть, як усе пройшло, у [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
