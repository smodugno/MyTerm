---
title: MyTerm 0.1.0-rc.4 : des dizaines d’onglets sans « Too many open files », et Open all quatre hôtes à la fois
slug: release-candidate-4
publish: 2026-12-04
kind: announcement
summary: RC4 relève la limite de fichiers ouverts : des dizaines d’onglets sans « Too many open files », et Open all authentifie vraiment quatre hôtes à la fois.
source: 9892a38e69b1
---

[MyTerm v0.1.0-rc.4](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4) a été publiée sur GitHub le 4 décembre 2026. Elle corrige les deux problèmes connus de [RC3](/news/release-candidate-3), tous deux trouvés lors des tests manuels de RC3 sur macOS, et ne change rien d’autre. C’est encore une version préliminaire : il n’existe pas encore de version stable.

## Télécharger et vérifier

Sur la [page de la version](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.4) : `.dmg` et `.zip` pour les Mac Apple silicon, `.msi` et `.zip` portable pour Windows x64, `.deb`, `.rpm`, AppImage et `.tar.gz` pour Linux x64. L’app Mac est signée et notarisée par Apple ; les fichiers Windows et Linux ne sont pas encore signés, si bien que Windows SmartScreen affiche un avertissement. Vérifiez chaque fichier avec `SHA256SUMS` ([comment faire](/articles/is-MyTerm-safe-to-install)).

## Corrigé

### Des dizaines d’onglets sans « Too many open files »

Avec 47 onglets ouverts (30 sessions SSH lancées par **Open all** et 17 shells locaux), le shell local suivant échouait avec « Too many open files (os error 24) », et de nouveau quand on réessayait. Une app Mac lancée depuis le Finder ou le Dock reçoit une limite souple (soft limit) de 256 fichiers ouverts, et MyTerm ne la relevait jamais, alors que chaque onglet de terminal occupe quelques descripteurs de fichiers. Désormais, MyTerm relève sa propre limite souple au démarrage, jusqu’à la limite stricte (hard limit) mais à 10 240 au plus, sur macOS et Linux. Il ne l’abaisse jamais, et son démarrage n’échoue jamais pour cette raison. Windows n’a pas de telle limite ([#129](https://github.com/smodugno/MyTerm/pull/129)).

### Open all s’authentifie sur quatre hôtes à la fois

**Open all** sur un dossier de 12 hôtes indiquait quatre connexions en cours et huit en attente, et pourtant le serveur voyait les 12 connexions avant qu’un seul mot de passe soit saisi. Quand un mot de passe échouait encore et encore, rien ne s’arrêtait. Quatre à la fois, cela compte sur les vrais réseaux : OpenSSH commence à refuser les connexions non authentifiées au-delà de son réglage `MaxStartups`, et un mauvais mot de passe essayé sur de nombreux hôtes peut verrouiller un compte. Désormais, un onglet garde sa place jusqu’à la fin de son authentification : réussie, échouée, essais épuisés, déconnexion ou fermeture. Une invite de mot de passe encore ouverte garde aussi la place. Une authentification échouée met le reste en pause, avec **Resume** et **Cancel the rest**, même si vous aviez fermé cette barre. Les sessions PROD n’entrent jamais dans la file d’attente ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Amélioré

- Chaque onglet de terminal utilise un descripteur de fichier de moins : 4 au lieu de 5 sur macOS, mesuré par un test ([#129](https://github.com/smodugno/MyTerm/pull/129)).
- Si la limite est malgré tout atteinte, le message l’indique, avec le nombre de terminaux ouverts, et suggère de fermer des onglets.
- Un **Open all** en pause sans rien en cours arrête son minuteur, de sorte qu’une fenêtre inactive ne fait aucun travail ([#130](https://github.com/smodugno/MyTerm/pull/130)).

## Ajouté

- `MyTerm_DEBUG_FDS=1` affiche la limite de fichiers ouverts avant et après son relèvement, pour les rapports de bug.

## Pas encore testé

- Les deux correctifs ont des tests de régression : l’un abaisse la limite à 256 puis ouvre 70 sessions de terminal locales ; l’autre compte les connexions acceptées dans un labo simulé et, sur l’ancien code, échoue avec 12 au lieu de 4.
- Pas encore refait à la main : l’app signée lancée depuis le Finder avec 47 vrais onglets ou plus, et **Open all** face à un vrai serveur SSH avec un mauvais mot de passe.
- Windows et Linux : CI seulement pour ces correctifs.

Vous travaillez avec de gros inventaires ? Consultez notre guide pour [gérer de nombreuses sessions SSH](/docs/guides/manage-many-ssh-sessions), et dites-nous ce que vous trouvez dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
