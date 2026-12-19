---
title: MyTerm 0.1.0-rc.3 : des reconnexions PROD plus sûres et un éditeur de session utilisable au clavier seul
slug: release-candidate-3
publish: 2026-12-04
kind: announcement
summary: RC3 : reconnecter en PROD demande deux appuis, Tab atteint chaque champ de l’éditeur de session, fiches de conflit plus claires, couleurs plus contrastées.
source: 232b734bf2ec
---

[MyTerm v0.1.0-rc.3](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3) a été publiée sur GitHub le 4 décembre 2026, juste après [RC2](/news/release-candidate-2). Elle corrige ce que les tests manuels de RC1 et RC2 sur macOS ont trouvé, surtout là où une erreur coûte le plus cher : les sessions de production et le clavier. C’est encore une version préliminaire, et la plus récente des versions candidates.

## Télécharger et vérifier

Sur la [page de la version](https://github.com/smodugno/MyTerm/releases/tag/v0.1.0-rc.3) : `.dmg` et `.zip` pour les Mac Apple silicon, `.msi` et `.zip` portable pour Windows x64, `.deb`, `.rpm`, AppImage et `.tar.gz` pour Linux x64. L’app Mac est signée et notarisée par Apple ; les fichiers Windows et Linux ne sont pas encore signés. Vérifiez chaque fichier avec `SHA256SUMS` ([comment faire](/articles/is-MyTerm-safe-to-install)).

## Corrigé

### La reconnexion PROD demande deux appuis

Après une coupure de connexion, un seul appui sur **R** ou un clic sur **Reconnect** reconnectait une session PROD. Désormais, le premier appui ne fait qu’armer la reconnexion, et la barre affiche « PROD: press R again or click Reconnect ». **Entrée** seule ne reconnecte jamais une session PROD, et **Échap** désarme. Les autres sessions se reconnectent toujours d’un seul appui ([#124](https://github.com/smodugno/MyTerm/pull/124)). Un onglet PROD inactif issu d’un espace de travail ne passe plus, avec **Tab**, qu’entre sa fiche et **Connect**.

### Tab atteint chaque champ de l’éditeur de session

Dans **New session**, Tab sautait le nom d’utilisateur et le port, puis tournait en rond dans les pastilles d’environnement : impossible de créer une session sans la souris. Tab suit désormais l’ordre affiché à l’écran, et les flèches choisissent à l’intérieur d’un groupe de pastilles ([#128](https://github.com/smodugno/MyTerm/pull/128)).

### Les fiches de conflit de fichiers disent où, et Échap fonctionne

Quand un téléchargement ou un envoi rencontre un fichier existant, la fiche nomme `user@host:port`, garde le nom de fichier entier et ne raccourcit que le dossier. **Échap** répond avec le bouton sûr (Skip, ou Cancel pour une suppression). Les caractères de contrôle et bidirectionnels des noms distants sont affichés, pas interprétés, si bien qu’un nom forgé ne peut pas se déguiser ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Retirer la marque PROD demande une confirmation visible

Le second Save était voulu, mais facile à manquer. Les boutons s’appellent désormais **Confirm save** et **Confirm & connect** ([#127](https://github.com/smodugno/MyTerm/pull/127)).

### Fermer un shell local occupé demande de nouveau confirmation

RC2 pouvait fermer sans demander un shell dans lequel tournait un programme. C’est corrigé ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Ajouté

- **Reopen closed tab** dans le menu des onglets, pour les dix derniers onglets, et un récapitulatif avant qu’un import n’écrive quoi que ce soit ([#122](https://github.com/smodugno/MyTerm/pull/122)).

## Amélioré

- **High contrast :** chaque couleur du terminal atteint au moins 7:1 ; **F2 rename** peut être annulé ([#122](https://github.com/smodugno/MyTerm/pull/122)).
- Les contrôles de publication sur les paquets ne peuvent plus réussir par accident ([#121](https://github.com/smodugno/MyTerm/pull/121)).

## Problèmes connus de RC3

- **Open all** sur un dossier lançait toutes les connexions d’un coup au lieu de quatre à la fois, et une authentification ayant épuisé ses essais de mot de passe ne mettait pas le reste en pause ([#130](https://github.com/smodugno/MyTerm/pull/130)).
- Avec environ 47 onglets ouverts sur macOS, un nouvel onglet pouvait échouer avec « Too many open files » ([#129](https://github.com/smodugno/MyTerm/pull/129)).

Les deux correctifs sont fusionnés et figurent dans les [préversions](https://github.com/smodugno/MyTerm/releases) ; ils seront dans la prochaine version candidate.

## Testé et pas encore testé

- Testé à la main : RC3 sur macOS (cette série a trouvé les problèmes connus), et le `.deb` de RC3 sur Ubuntu 26.04 sous X11 : terminal, presse-papiers, saisie en cyrillique, mise à l’échelle 2×, thème sombre.
- Les correctifs ci-dessus ont des tests automatisés ; la fiche de conflit n’a pas encore été essayée avec un vrai serveur SFTP.
- Pas testé à la main : Windows (CI seulement), Wayland, Mac Intel.

Vous gérez beaucoup de sessions SSH ? Notre [guide](/docs/guides/manage-many-ssh-sessions) traite des dossiers et des environnements. Dites-nous ce que vous trouvez dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
