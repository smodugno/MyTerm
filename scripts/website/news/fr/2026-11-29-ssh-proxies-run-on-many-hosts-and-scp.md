---
title: Proxys SSH, une commande sur de nombreux hôtes et SCP pour les équipements réseau
slug: ssh-proxies-run-on-many-hosts-and-scp
publish: 2026-11-29
kind: announcement
summary: SSH via SOCKS5, HTTP et commandes proxy, une commande sur de nombreux hôtes avec un canari d'abord, et SCP pour les équipements sans SFTP. Préversions.
source: c0b711fb87a6
---

Tout ce qui suit est fusionné dans la branche principale et arrive dans la prochaine préversion, sauf mention contraire. Les nouvelles fonctions sont des premières étapes, marquées partielles.

## Nouveautés

### SSH via un proxy

Une session SSH enregistrée peut passer par un proxy SOCKS5, un proxy HTTP CONNECT ou une commande proxy, comme le gestionnaire de sessions d'un fournisseur cloud (`aws ssm start-session --target %h`). Cela se règle dans l'éditeur de session, sous **Network → Proxy** ([#38](https://github.com/smodugno/MyTerm/pull/38)).

- Il fonctionne aussi devant des hôtes de rebond.
- Une commande proxy est une liste d'arguments, jamais une ligne de shell.
- Le mot de passe d'un proxy vient uniquement d'un identifiant de mot de passe nommé dont la liste d'hôtes comprend le proxy, et il demande le moteur SSH intégré.
- Une session aux réglages de proxy invalides ne s'ouvre pas ; elle ne se rabat jamais sur une connexion directe.
- Avec le moteur OpenSSH du système, les commandes proxy sont refusées sous Windows pour l'instant.

### Lancer une commande sur de nombreux hôtes

**Tools → Run command on hosts…** reprend les hôtes sélectionnés dans la barre latérale ([#40](https://github.com/smodugno/MyTerm/pull/40)).

- **Preview** liste chaque hôte avec son environnement, son adresse, sa chaîne de rebonds et sa façon de se connecter.
- Un hôte canari passe en premier ; vous lisez son résultat, puis appuyez sur Continue.
- Les hôtes PROD, et ceux sans environnement, demandent chacun une coche et ont leur propre canari.
- Un enregistrement d'audit est écrit avant tout envoi.
- Les résultats sont regroupés par sortie identique et s'exportent en TSV ou en JSON.

Moteur intégré seulement ; pas encore de commandes sur plusieurs lignes.

### SCP quand un équipement n'a pas de SFTP

Routeurs, commutateurs et appliances refusent souvent SFTP. Le panneau Files passe maintenant en **SCP mode** : saisissez un chemin, puis **Download** ou **Upload files…**, sur la connexion même du terminal ([#41](https://github.com/smodugno/MyTerm/pull/41)).

- Avec les sommes de contrôle activées, les deux sens sont vérifiés par SHA-256.
- Remplacer un fichier existant demande confirmation : SCP ne peut pas écrire sous un nom temporaire.
- Fichiers isolés seulement ; pas encore de dossiers.

### Petits ajouts

- tmux, vim et neovim peuvent copier dans votre presse-papiers (OSC 52), seulement juste après une saisie dans ce volet et jusqu'à 1 Mo. ⌘-clic (Ctrl-clic sous Windows et Linux) ouvre les adresses web ([#34](https://github.com/smodugno/MyTerm/pull/34)).
- Le moteur SSH intégré propose en premier l'échange de clés post-quantique ML-KEM ([#37](https://github.com/smodugno/MyTerm/pull/37)).
- Le site a une page [feuille de route](/roadmap) ([#42](https://github.com/smodugno/MyTerm/pull/42)).

## Corrigé

- La zone Connect accepte les adresses `rdp://` et `vnc://` ; fermer un onglet avec un RDP actif nomme la session au lieu de « 0 live sessions » ([#32](https://github.com/smodugno/MyTerm/pull/32)).
- La correction du texte blanc invisible dans le thème High contrast est fusionnée ([#30](https://github.com/smodugno/MyTerm/pull/30)).
- Une mise à jour de bibliothèque après un avis de sécurité sur curve25519-dalek ; nos builds n'utilisaient pas le code concerné ([#36](https://github.com/smodugno/MyTerm/pull/36)).
- La page [confidentialité](/privacy) mentionne désormais Cloudflare Web Analytics, qui ne dépose aucun cookie ([#35](https://github.com/smodugno/MyTerm/pull/35), [#39](https://github.com/smodugno/MyTerm/pull/39)).
- **Préversion du copier-coller RDP (encore en relecture, pas encore fusionnée) :** copier plusieurs fichiers dans la session distante ne mettait que le premier dans le presse-papiers du Mac, et le Finder collait un seul fichier. Désormais tous y vont, et une écriture incomplète est signalée comme erreur. Trouvé lors d'un test réel contre Windows Server 2022 ([a0cfb84](https://github.com/smodugno/MyTerm/commit/a0cfb84)).

## Pas encore testé

Les tests macOS et Windows sur GitHub sont sautés pour le moment ; ces changements n'ont passé que l'exécution Linux. Les proxys, SCP et Run on hosts n'ont pas été essayés à la main sous Windows ni sous Linux, et leurs nouveaux écrans n'ont pas été regardés dans l'application en marche. SCP n'a encore vu aucun vrai équipement réseau, et SCP via le moteur OpenSSH du système n'a pas été testé de bout en bout.

Vous avez essayé ? Dites-nous ce qui a marché dans une [issue](https://github.com/smodugno/MyTerm/issues).
