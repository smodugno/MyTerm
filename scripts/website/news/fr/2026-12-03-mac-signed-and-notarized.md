---
title: MyTerm pour Mac est désormais signé et notarisé par Apple ; le Microsoft Store arrive avec RC1
slug: mac-signed-and-notarized
publish: 2026-12-03
kind: announcement
summary: Les builds Mac sont signés avec un Developer ID et notarisés par Apple : macOS les ouvre sans avertissement. Microsoft Store et Homebrew arrivent avec RC1.
source: 52271690d222
---

Jusqu’à aujourd’hui, chaque téléchargement de MyTerm pour Mac était non signé, et macOS le disait : « développeur non identifié », voire « endommagé ». C’est terminé. Tout ce qui suit décrit l’état au 3 décembre 2026.

## Les nouveautés

### Signé et notarisé sur macOS

Les builds Mac de la branche principale sont désormais signés avec l’Apple Developer ID du projet, **Developer ID Application: Pavel Stegnii**, et notarisés par Apple ([#98](https://github.com/smodugno/MyTerm/pull/98)). Nous avons vérifié le premier, le build 0bbbf8d, dans son journal : `spctl` indique `source=Notarized Developer ID` pour l’app comme pour le .dmg, et le ticket de notarisation est agrafé aux deux. Agrafé signifie que le Mac peut vérifier le ticket sans interroger Apple d’abord.

Pour vous, un double-clic ouvre MyTerm. La première fois, macOS demande une seule fois s’il faut ouvrir une app téléchargée depuis Internet, comme pour toute app hors de l’App Store. Plus besoin de passer par **Confidentialité et sécurité** (Privacy & Security) pour cliquer sur **Ouvrir quand même** (Open Anyway), ni de commande `xattr`. Notre article [MyTerm est-il sûr à installer ?](/articles/is-MyTerm-safe-to-install) montre comment vérifier la signature vous-même dans le Terminal.

La nouvelle icône **Trail** est aussi dans l’app : le Dock et le Finder l’affichent ([#96](https://github.com/smodugno/MyTerm/pull/96), [#108](https://github.com/smodugno/MyTerm/pull/108)). La fenêtre About montre encore l’ancienne tuile ; ce correctif est en revue.

### Homebrew, avec RC1

Un tap Homebrew est prêt. Une fois v0.1.0-rc.1 publiée, cette commande installera les versions candidates :

```
brew install --cask smodugno/tap/MyTerm@rc
```

Elle ne fonctionne pas encore : le tap reçoit son premier cask avec RC1.

### Microsoft Store, avec RC1

Le compte développeur et le nom dans le Store sont en place. La tâche qui soumet chaque version au Store depuis le pipeline de publication est en revue. La première version partira chez Microsoft avec RC1. L’examen de Microsoft prend en général un à trois jours ouvrés. Après approbation, la page du Store sera apps.microsoft.com/detail/9P17PJMVCL8P. Elle n’est pas encore en ligne, et MyTerm n’est pas dans le Store aujourd’hui.

Pourquoi le Store compte : Microsoft signe ce qu’il distribue, donc une installation depuis le Store n’affiche aucun avertissement SmartScreen. Les fichiers .msi et .zip sur GitHub restent non signés pour l’instant, et Windows peut donc avertir à leur sujet.

## Corrigé

- Les messages « endommagé » et « développeur non identifié » sur macOS, pour les builds à partir de 0bbbf8d.
- L’icône vide dans le Dock sur le macOS le plus récent ([#88](https://github.com/smodugno/MyTerm/discussions/88)).

## Pas encore testé

- La signature a été vérifiée dans le journal du build, pas encore en téléchargeant une préversion sur un Mac neuf pour l’ouvrir.
- Les builds Mac sont réservés à Apple silicon. Il n’y a pas encore de build Intel.
- La commande Homebrew et la fiche du Store ne pourront être testées qu’une fois RC1 disponible.

Chaque téléchargement est toujours accompagné d’un fichier `SHA256SUMS`, et MyTerm reste gratuit, sans compte et sans télémétrie. Une question, ou un avertissement que vous voyez encore ? Dites-le-nous dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
