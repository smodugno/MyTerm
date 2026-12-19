---
title: MyTerm 0.1.0 version candidate 1 est disponible
slug: release-candidate-1
publish: 2026-12-03
kind: announcement
summary: La première version candidate, v0.1.0-rc.1 : une app Mac signée et notarisée, des paquets Windows et Linux, et tout ce qui est arrivé depuis le 1er décembre.
source: c9dbda3c0002
---

[MyTerm v0.1.0-rc.1](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.1) a été publiée sur GitHub le 3 décembre 2026. Une version candidate est un build que nous livrerions comme 0.1.0 si les tests ne trouvent rien de grave. C’est encore une version préliminaire : il n’existe pas encore de version stable.

## Téléchargements

| Système | Fichiers |
|---|---|
| macOS (Apple silicon) | `.dmg`, `.zip`, ou `brew install --cask smodugno/tap/MyTerm@rc` |
| Windows (x64) | `.msi`, `.zip` portable |
| Linux (x64) | `.deb`, `.rpm`, AppImage, `.tar.gz` |

L’app Mac est signée avec notre Developer ID et notarisée par Apple ([actualité](/news/mac-signed-and-notarized)). Les fichiers Windows et Linux ne sont pas encore signés, donc Windows SmartScreen affiche un avertissement : **Informations complémentaires** (More info), puis **Exécuter quand même** (Run anyway). Vérifiez chaque fichier avec `SHA256SUMS`. La version contient aussi un paquet Microsoft Store (`.msix`) destiné à la soumission au Store ; MyTerm n’est pas encore dans le Store. Les sessions enregistrées, les réglages et les entrées du trousseau sont repris des préversions précédentes.

## Ajouté depuis nos derniers articles

- **Espaces de travail (workspaces) :** enregistrez onglets, volets divisés et titres sous un nom, puis rouvrez-les en onglets inactifs qui ne se connectent qu’à votre demande. En option : restaurer la dernière session au démarrage, et ouvrir d’un coup un dossier entier ou une sélection ([#70](https://github.com/smodugno/MyTerm/pull/70)).
- **RDP dans un onglet :** intégré par défaut, si bien qu’un Mac n’a besoin d’aucune application Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)) ; les serveurs sans NLA comme xrdp, et le pipeline graphique de GNOME ([#28](https://github.com/smodugno/MyTerm/pull/28)) ; le copier-coller de texte et de fichiers ([#74](https://github.com/smodugno/MyTerm/pull/74)).
- **Copy on select** et collage par un bouton de la souris, tous deux désactivés par défaut ([#95](https://github.com/smodugno/MyTerm/pull/95)).
- **Des rapports de plantage** qui restent sur votre ordinateur, avec une note au démarrage suivant. Rien n’est envoyé nulle part ([#83](https://github.com/smodugno/MyTerm/pull/83)).
- **Avis de mise à jour signés :** les clés de signature des mises à jour sont intégrées et les métadonnées de mise à jour de RC1 sont signées, si bien que RC1 pourra être informée de la version suivante ([#94](https://github.com/smodugno/MyTerm/pull/94)).
- L’icône **Trail** dans le Dock, le Finder, le menu Démarrer et les lanceurs Linux ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)).
- **En coulisses :** un modèle de menaces couvrant toute l’application ([#92](https://github.com/smodugno/MyTerm/pull/92)), et le fuzzing des analyseurs du terminal et de ZMODEM à chaque exécution de la CI, qui a trouvé un bug de nom de fichier ([#85](https://github.com/smodugno/MyTerm/pull/85), [#91](https://github.com/smodugno/MyTerm/pull/91)).

## Corrigé

- **Contrôle de flux SSH.** Le moteur intégré fermait un canal quand un serveur rapide allait plus vite qu’un onglet occupé. Désormais, c’est le serveur qui attend ([#80](https://github.com/smodugno/MyTerm/pull/80)). Les vérifications de phrase de passe ne bloquent plus les autres onglets ([#75](https://github.com/smodugno/MyTerm/pull/75)).
- **Les fichiers enregistrés survivent à un plantage en pleine sauvegarde**, et un fichier de réglages endommagé est mis de côté au lieu d’être perdu ([#73](https://github.com/smodugno/MyTerm/pull/73)).
- Enregistrer un identifiant pouvait figer la fenêtre sous macOS ([#99](https://github.com/smodugno/MyTerm/pull/99)).
- Les dialogues PROD sont entièrement utilisables au clavier ([#104](https://github.com/smodugno/MyTerm/pull/104)).
- Les paquets Linux portables plantaient au démarrage ([#107](https://github.com/smodugno/MyTerm/pull/107)).
- Deux sessions RDP vers un même hôte sur des ports différents ouvrent désormais des onglets distincts ([#100](https://github.com/smodugno/MyTerm/pull/100)).

## Problèmes connus de RC1

Les étiquettes d’environnement personnalisées, le changement ou l’oubli d’un mot de passe enregistré, et les correctifs de la protection du collage en PROD, du redimensionnement RDP, des gros fichiers via le presse-papiers RDP et des noms d’utilisateur RDP avec des espaces sont arrivés après RC1. Ils figurent dans les dernières préversions et seront dans RC2. L’[article suivant](/news/since-rc1-labels-and-password-changes) les présente.

## Pas encore testé

- Les fichiers RC1 sous Windows et Linux, à la main : pour l’instant, la CI les installe et les lance ; la série de tests manuels portait sur le build précédant RC1.
- La commande `brew install` sur un Mac neuf.
- Un avis de mise à jour de RC1 vers une version plus récente : il faut RC2 pour cela.

Un problème ? Dites-le-nous dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
