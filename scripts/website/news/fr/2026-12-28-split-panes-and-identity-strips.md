---
title: Volets divisés, saisie multiple et une bande d’identité par volet
slug: split-panes-and-identity-strips
publish: 2026-12-28
summary: Jusqu’à neuf volets par onglet sur une connexion SSH, la saisie dans tous à la fois sans toucher la production par accident, et une bande sur chaque volet.
image: assets/crops/split-detail.png
image_alt: Deux volets zsh locaux côte à côte, chacun avec sa propre bande d’identité.
image_full: assets/shots1120/terminal-split-dark.png
image_caption: Deux volets dans un onglet, chacun avec sa propre bande d’identité. Données de démonstration fictives.
source: 68c0f76f7f5e
---

Les volets divisés sont arrivés dans MyTerm le 27 novembre 2026 ([05543fd](https://github.com/smodugno/MyTerm/commit/05543fd)), et la façon dont chaque volet affiche son identité a été reprise le 28 novembre.

## Diviser

Un onglet contient jusqu’à neuf volets, disposés en colonnes, en lignes ou en grille (Change Split Layout passe de l’un à l’autre).

| Action | macOS | Windows et Linux |
|---|---|---|
| Diviser à droite | ⌘D | Alt+Shift+= |
| Diviser en bas | ⌘⇧D | Alt+Shift+- |
| Volet suivant / précédent | ⌘] / ⌘[ | depuis la palette de commandes |
| Fermer le volet actif | ⌘W | Ctrl+Shift+W |

Vous pouvez aussi cliquer sur un volet pour lui donner le focus. Sur les onglets SSH, une division réutilise la connexion de l’onglet, si bien que le nouveau volet ouvre un shell sans seconde authentification. Cela a été vérifié sur une VM de laboratoire avec trois volets.

Fermer un seul volet actif dans une division demande d’abord confirmation, comme pour la fermeture d’un onglet avec des sessions actives.

## La saisie multiple

La saisie multiple (⌘⌥I sur macOS, Ctrl+Shift+I sous Windows et Linux) tape dans tous les volets de l’onglet à la fois : touches, texte de méthode de saisie et collages confirmés. Chaque volet concerné reçoit un contour et un badge MULTI-INPUT, et une bande permanente indique combien de volets sont inclus et propose un bouton Stop.

Les volets de production sont exclus par défaut. Vous les incluez par un second clic délibéré, et un anneau distinct montre quels volets participent, pour qu’on ne puisse pas le confondre avec le focus clavier ([cd56c0b](https://github.com/smodugno/MyTerm/commit/cd56c0b)). La saisie multiple a aussi désormais sa propre couleur au lieu de l’ambre du staging, si bien que « taper dans plusieurs volets » et « ceci est du staging » ne se ressemblent plus.

## Une bande par volet

Le 28 novembre, la bande d’identité de chaque volet a commencé par sa propre plaque d’environnement et sa bande de couleur ([c281596](https://github.com/smodugno/MyTerm/commit/c281596)). Un onglet peut contenir un volet de staging et un volet de production côte à côte. L’onglet affiche le plus sensible des deux, et la barre d’état suit le volet actif. Le volet actif est marqué par une ligne d’accent au lieu d’un cadre autour de tout le volet ([f8488b5](https://github.com/smodugno/MyTerm/commit/f8488b5)). Le panneau Files et le Commander prennent leur environnement de leur propre volet, pas de l’onglet ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

En vérifiant cela, un vrai bug est apparu : avec un chemin de dossier personnel long, le chemin de repli du socket de contrôle OpenSSH dans le dossier temporaire de macOS dépassait la limite de 104 octets, et ssh échouait avec « ControlPath too long ». MyTerm essaie désormais des chemins candidats jusqu’à ce que l’un d’eux tienne, avec un `/tmp` dont le propriétaire est vérifié en dernier recours.

## Pas encore fait

Au 28 novembre 2026, les divisions sont plates : pas d’arbres de divisions imbriquées, pas de déplacement du focus par direction, pas de redimensionnement par glisser, et les dispositions ne sont ni enregistrées ni restaurées. Ces points sont listés sous TERM-004 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
