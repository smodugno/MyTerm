---
title: MyTerm 0.1.0-rc.2 : vos propres étiquettes d’environnement et le changement de mot de passe
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: RC2 : étiquettes d’environnement sur mesure, Change et Forget pour les mots de passe, collage PROD plus strict, correctifs RDP. Signée et notarisée sur macOS.
source: 83979e32926c
---

[MyTerm v0.1.0-rc.2](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) a été publiée sur GitHub le 4 décembre 2026, quelques secondes avant RC3. C’est RC1 ([actualité](/news/release-candidate-1)) plus tout ce qui a été fusionné le 3 décembre, que notre article [Depuis RC1](/news/since-rc1-labels-and-password-changes) présente en détail. C’est encore une version préliminaire : il n’existe pas encore de version stable. Si vous installez aujourd’hui, prenez [RC3](/news/release-candidate-3), qui corrige les problèmes connus ci-dessous.

## Télécharger et vérifier

La [page de la version](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.2) propose un `.dmg` et un `.zip` pour les Mac Apple silicon, un `.msi` et un `.zip` portable pour Windows x64, et des `.deb`, `.rpm`, AppImage et `.tar.gz` pour Linux x64. L’app Mac est signée avec notre Developer ID et notarisée par Apple. Les fichiers Windows et Linux ne sont pas encore signés, donc Windows SmartScreen affiche un avertissement avant le premier lancement. Vérifiez chaque fichier avec `SHA256SUMS`, par exemple avec `shasum -a 256 -c SHA256SUMS --ignore-missing` ; voir [comment vérifier un téléchargement](/articles/is-MyTerm-safe-to-install).

## Ajouté

### Vos propres étiquettes d’environnement

Chaque équipe nomme ses environnements à sa façon : DEV, QA, UAT, le nom d’un client. **Settings → Hosts → Environment labels** accepte désormais les vôtres, chacune avec une couleur et un interrupteur **production-like**. Une étiquette « comme la production » reçoit toutes les protections de PROD : la protection du collage, pas de reconnexion automatique et la bande PROD. Le réseau en production d’un client est ainsi protégé comme votre propre production ([#105](https://github.com/smodugno/MyTerm/pull/105)). Le fonctionnement du marquage PROD est décrit dans le [modèle de sécurité](/docs/security).

### Change et Forget pour un mot de passe enregistré

Les mots de passe se renouvellent. **Change password…** et **Forget password** dans l’éditeur de session modifient ou suppriment le mot de passe dans le trousseau du système, sans supprimer la session ([#101](https://github.com/smodugno/MyTerm/pull/101)).

### Option as Meta et Alt as Meta

Pour Emacs et les déplacements mot par mot dans le shell : touche Option gauche, droite ou les deux sur macOS, Alt sous Windows et Linux ; désactivé par défaut ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Corrigé

- **Protection du collage en PROD :** une seule commande terminée par un saut de ligne s’exécutait immédiatement en PROD. Désormais, tout collage contenant un saut de ligne demande d’abord confirmation ([#102](https://github.com/smodugno/MyTerm/pull/102)).
- **Remember this password** fonctionne après une faute de frappe ([#101](https://github.com/smodugno/MyTerm/pull/101)).
- **RDP :** plus de bureau noir après un redimensionnement ([#97](https://github.com/smodugno/MyTerm/pull/97)), les gros fichiers du presse-papiers arrivent avec une progression ([#103](https://github.com/smodugno/MyTerm/pull/103)), et les noms d’utilisateur avec des espaces fonctionnent ([#117](https://github.com/smodugno/MyTerm/pull/117)).
- **Shift+F10** atteint le programme du terminal ([#106](https://github.com/smodugno/MyTerm/pull/106)).

## Amélioré

- Un **Cmd-clic** sur une simple adresse web demande avant d’ouvrir ; **Entrée** ouvre le seul hôte restant dans un filtre, sauf s’il est en PROD ; **Move Tab Left** et **Right** dans le menu Window de macOS ([#106](https://github.com/smodugno/MyTerm/pull/106)).
- La fenêtre About affiche la nouvelle icône ([#110](https://github.com/smodugno/MyTerm/pull/110)).

## Problèmes connus, corrigés dans RC3

- Dans certains shells, fermer un onglet de shell local pouvait sauter la question alors qu’un programme tournait ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- En PROD, un seul appui sur Reconnect suffisait à reconnecter une session après une coupure ([#124](https://github.com/smodugno/MyTerm/pull/124)).
- Dans une nouvelle session, Tab sautait les champs du nom d’utilisateur et du port ([#128](https://github.com/smodugno/MyTerm/pull/128)).

## Pas encore testé

- RC1 et RC2 ont été testées à la main sur macOS ; ces séries de tests ont trouvé les problèmes ci-dessus. Sous Windows, la CI installe et lance les fichiers ; personne n’a encore testé RC2 à la main sur ce système.
- Les paquets Linux de RC2, à la main sur un poste de travail.
- Les gros fichiers du presse-papiers RDP avec un serveur Windows.
- Un avis de mise à jour de RC1 vers RC2.

Des questions ou des problèmes ? Dites-le-nous dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
