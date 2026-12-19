---
title: MyTerm 0.1.0-rc.5 : raccourcis avec Shift sous Windows et Linux, commandes entières dans les journaux de session et une vérification des mises à jour qui trouve la RC suivante
slug: release-candidate-5
publish: 2026-12-04
kind: announcement
summary: RC5 corrige les raccourcis Shift sous Windows et Linux, les longues commandes en journal texte et la mise à jour. RC1 à RC4 ne voient pas RC5 : téléchargez-la.
source: 45a379546f85
---

[MyTerm v0.1.0-rc.5](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5) a été publiée sur GitHub le 4 décembre 2026. Elle corrige ce que les tests de [RC4](/news/release-candidate-4) sous Linux ont trouvé : raccourcis clavier, journaux de session en texte et vérification des mises à jour. C’est encore une version préliminaire ; il n’existe pas encore de version stable.

## Sous RC1 à RC4 ? Récupérez RC5 une fois à la main

Avec les réglages par défaut, RC1 à RC4 ne savent pas que RC5 existe : toutes les versions de MyTerm sont jusqu’ici des préversions, et ces versions ne les cherchent que si **Include preview builds** est activé, ce qui n’était pas le cas par défaut. Téléchargez RC5 une fois depuis la [page de téléchargement](/download), ou ouvrez **Help › Updates…**, activez **Include preview builds** et cliquez sur **Check now**. À partir de RC5, les versions candidates trouvent d’elles-mêmes les plus récentes.

## Télécharger et vérifier

Sur la [page de la version](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.5) : `.dmg` et `.zip` pour les Mac Apple silicon, `.msi` et `.zip` portable pour Windows x64, `.deb`, `.rpm`, AppImage et `.tar.gz` pour Linux x64. L’app Mac est signée et notarisée par Apple ; les fichiers Windows et Linux ne sont pas encore signés, et Windows SmartScreen avertit. Vérifiez chaque fichier avec `SHA256SUMS` ([comment faire](/articles/is-MyTerm-safe-to-install)). Sur Mac, `brew install --cask smodugno/tap/MyTerm@rc` installe aussi RC5.

## Corrigé

### Raccourcis avec Shift sous Windows et Linux

**Ctrl+Shift+,** tapait `<` dans le shell au lieu d’ouvrir les réglages, et **Alt+Shift+=** et **Alt+Shift+-** ne divisaient pas le panneau. Windows et Linux signalent Shift avec une touche de ponctuation comme le caractère déjà transformé, sans Shift, si bien que ces raccourcis ne correspondaient jamais. Ils correspondent désormais aussi à cette forme, et le shell ne reçoit plus le caractère. macOS ne change pas ([#133](https://github.com/smodugno/MyTerm/pull/133)).

### Longues commandes dans les journaux de session en texte

Une commande plus large que le panneau était enregistrée brouillée, sa fin écrite par-dessus l’invite : le journal ne connaissait pas la largeur du panneau. Désormais il suit la largeur à chaque redimensionnement et rejoue l’édition de la ligne comme l’écran l’affiche : une commande repliée sur plusieurs rangées est une seule ligne du journal. Testé avec des sessions bash et zsh enregistrées ([#135](https://github.com/smodugno/MyTerm/pull/135)).

### La vérification des mises à jour

- Une version candidate cherche désormais par défaut des versions candidates plus récentes. Les versions stables ne reçoivent toujours que des versions stables ; votre propre choix et la stratégie de l’administrateur priment toujours.
- Parmi les versions signées, la plus haute est choisie, et non la première listée par GitHub.
- Sous Linux, une copie du `.tar.gz` sur un ordinateur où le `.deb` est aussi installé n’est plus prise pour l’installation `.deb` ([#136](https://github.com/smodugno/MyTerm/pull/136)).

## Amélioré

- Les journaux texte en mode **New file** reçoivent désormais les lignes d’en-tête et de pied qui nomment la session, l’hôte et l’heure. **Settings › Logging › Header and footer lines** est activé par défaut, y compris dans les réglages existants. Les journaux Raw ne changent pas ([#135](https://github.com/smodugno/MyTerm/pull/135)).

## Problèmes connus

- Là où Alt+Shift change la disposition du clavier, les raccourcis avec Alt et Shift ne peuvent pas être tapés : le système les intercepte avant. Utilisez le menu de l’onglet, le menu **Pane** ou la palette de commandes (BUG-048, ouvert).
- Les nouvelles formes utilisent les caractères de la disposition américaine ; sur une disposition allemande, par exemple, Ctrl+Shift+, n’ouvre toujours pas les réglages.

## Pas encore testé

- Windows 11 à la main : la machine du labo est encore en préparation. Sous Windows, ces corrections ne sont vérifiées que par la CI ; la correction des mises à jour a été vérifiée en conditions réelles sous Linux.
- L’installation d’une mise à jour depuis l’app.
- Les dispositions de clavier autres qu’américaine, et Wayland : les raccourcis Linux ont été vérifiés sous X11 avec des touches simulées.
- Les journaux d’une vraie session SSH, et un nouveau test à la main de ces corrections sous macOS.

Un problème ? Dites-le-nous dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
