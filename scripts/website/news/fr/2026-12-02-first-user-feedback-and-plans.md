---
title: Les premiers utilisateurs essaient MyTerm. Voici leurs demandes
slug: first-user-feedback-and-plans
publish: 2026-12-02
kind: announcement
summary: RDP intégré par défaut, Copy on select et icône Mac : corrigés. Changement de mot de passe et étiquettes : en cours. Plus les résultats des tests RC et un plan.
source: 2c99e403bcc2
---

Des personnes extérieures au projet utilisent désormais les préversions et nous écrivent dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). Six fils sont arrivés les 1er et 2 décembre 2026. Merci. Voici l’état au 3 décembre.

## Ce que les testeurs ont demandé

| Demande | Statut |
|---|---|
| Ouvrir les sessions RDP sur Mac sans l’application de Microsoft ([#89](https://github.com/smodugno/MyTerm/discussions/89)) | **Corrigé** dans [#93](https://github.com/smodugno/MyTerm/pull/93) |
| Copy on select, comme dans PuTTY ([#90](https://github.com/smodugno/MyTerm/discussions/90)) | **Corrigé** dans [#95](https://github.com/smodugno/MyTerm/pull/95) |
| Icône vide dans le Dock sur le macOS le plus récent ([#88](https://github.com/smodugno/MyTerm/discussions/88)) | **Corrigé** dans [#96](https://github.com/smodugno/MyTerm/pull/96) |
| Changer ou oublier un mot de passe enregistré ([#87](https://github.com/smodugno/MyTerm/discussions/87)) | En cours |
| Vos propres étiquettes d’environnement à côté de PROD ([#86](https://github.com/smodugno/MyTerm/discussions/86)) | En cours |
| Un plugin Git ([#66](https://github.com/smodugno/MyTerm/discussions/66)) | Viendra avec le système de plugins, plus tard |

Nous n’écrivons « corrigé » qu’une fois la pull request fusionnée.

**RDP.** On a demandé à un testeur d’installer Windows App, alors que MyTerm a son propre onglet RDP. Désormais, les sessions RDP s’ouvrent par défaut dans cet onglet. **Settings → Remote desktop → RDP client** bascule entre Built-in et System app, et chaque session a son propre choix **Open in**. Deux limites demeurent : une session via un tunnel SSH exige toujours l’application du système, et le VNC s’ouvre encore dans la visionneuse du système.

**Copy on select** est un réglage, désactivé par défaut, avec en option le collage par bouton de souris ; le collage dans une session PROD demande toujours confirmation. L’**icône Mac** adopte désormais le format qu’attendent les versions récentes de macOS ; nous n’avons pas vu l’icône vide sur notre macOS 26, l’auteur du fil confirmera donc le correctif. Les trois correctifs arriveront avec la prochaine préversion.

**En cours.** **Change password** et **Forget password** arrivent dans l’éditeur de session et la fenêtre Credentials. Les étiquettes personnalisées (DEV, QA, le nom d’un client) reçoivent une couleur et, en option, un indicateur « comme la production ». En attendant les plugins, `git`, `lazygit` et `tig` fonctionnent dans n’importe quel onglet.

## Ce qu’ont trouvé les tests de la version candidate

Le premier build de version candidate a subi des tests manuels indépendants sous macOS, Windows et Linux. Ils ont révélé de vrais problèmes, et RC1 ne sortira pas avec eux :

- Sous macOS, enregistrer un identifiant pouvait figer l’application. **Corrigé** dans [#99](https://github.com/smodugno/MyTerm/pull/99).
- **Remember password** ne fonctionnait pas toujours. En cours.
- Un des chemins de collage vers une session PROD contournait la protection du collage. En cours.
- Les paquets Linux portables plantaient au démarrage. **Corrigé** dans [#107](https://github.com/smodugno/MyTerm/pull/107).
- Un onglet RDP ne se redessinait pas toujours après un redimensionnement. En cours.
- Les dialogues PROD n’étaient pas entièrement utilisables au clavier. **Corrigé** dans [#104](https://github.com/smodugno/MyTerm/pull/104).

## Téléchargements Mac signés : en cours

MyTerm dispose désormais d’un compte Apple Developer et d’un certificat Developer ID. La signature et la notarisation dans la CI sont fusionnées ([#98](https://github.com/smodugno/MyTerm/pull/98)), mais aucun build signé n’a encore été vérifié. À partir du prochain build, les téléchargements Mac seront signés avec Developer ID et notarisés par Apple, et s’ouvriront sans l’avertissement « endommagé » ou « développeur non identifié ». Nous n’utiliserons pas le Mac App Store : son bac à sable bloque les shells, ssh-agent, les ports série et `~/.ssh`. Nous prévoyons plutôt Homebrew.

## La suite, et quand

Tout ceci est **prévu**. Les dates sont approximatives, et les dates peuvent bouger.

| Quand (environ) | Quoi |
|---|---|
| Décembre 2026 | **RC1**, après les derniers correctifs ci-dessus. |
| Décembre 2026 ou janvier 2027 | **RC2**, pour tester les avis de mise à jour signés dans l’application. Les clés du propriétaire pour signer les mises à jour sont désormais intégrées ([#94](https://github.com/smodugno/MyTerm/pull/94)), et RC1 pourra apprendre que RC2 existe. |
| 1er trimestre 2027 | Le Microsoft Store ; Homebrew pour macOS. |
| 2027 | Le système de plugins (et Git avec lui), un écran pour le coffre, le VNC intégré. |

La [feuille de route](/roadmap) reprend le même plan.

## Dites-nous ce qui manque

Vous avez essayé une préversion ? Dites-nous ce qui a cassé ou manque dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions). Masquez les noms d’hôtes et adresses sur vos captures d’écran.
