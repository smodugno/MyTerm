---
title: Telnet, SSH et outils réseau testés contre des serveurs publics
slug: public-interop-telnet-ssh-tools
publish: 2027-02-15
summary: Six services Telnet, quatre implémentations SSH et les outils réseau, testés en lecture seule le 28 novembre 2026. Deux vrais bugs trouvés et corrigés.
source: 41bbdb8031f6
---

Tester contre son propre code prouve seulement que ce code est d’accord avec lui-même. Le 28 novembre 2026, le client Telnet, le moteur SSH intégré et les outils réseau de MyTerm ont été confrontés à des services publics prévus pour un usage anonyme. Le compte rendu complet se trouve dans [PUBLIC_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/PUBLIC_INTEROP_2026-11-28.md).

## Les règles

Chaque essai était léger et en lecture seule : une connexion par serveur et par mode, pas de compte, pas de mot de passe (pas même les mots de passe de démonstration publiés), aucun canal SSH ouvert et aucune plage balayée. RDP et VNC ont été laissés de côté volontairement, car il n’existe pas de serveurs de test publics légitimes pour eux.

## Telnet : six serveurs, un bug

Une sonde a fait passer le vrai client par une dérivation qui enregistre chaque octet dans les deux sens. Elle a ensuite vérifié que le texte affiché par MyTerm était identique octet pour octet à un décodage indépendant de ce que le serveur avait envoyé. Les serveurs étaient telehack.com, freechess.org, nethack.alt.org, towel.blinkenlights.nl, aardmud.org et un BBS amateur. À eux tous, ils proposaient l’authentification, le chiffrement, la compression MUD, GMCP et le mode ligne, que le client a refusés. Le flux affiché correspondait à la référence sur chaque serveur, sans boucle de négociation.

**Le bug :** le BBS demande le type de terminal avant d’accepter formellement l’offre de MyTerm de l’envoyer. Le client ne répondait qu’une fois l’option convenue, si bien que le serveur n’apprenait jamais qu’il parlait à `xterm-256color`. Comme MyTerm avait fait l’offre, une telle demande vaut acceptation, comme dans le telnet BSD. Corrigé dans [559f224](https://github.com/smodugno/MyTerm/commit/559f224), avec un test de non-régression qui échoue sur l’ancien code.

## SSH : quatre implémentations, un bug

Le moteur intégré s’est connecté à github.com, gitlab.com, test.rebex.net et un serveur ssh-chat, en ne proposant qu’une clé jetable fraîchement générée et enregistrée nulle part. Il utilisait un fichier known_hosts temporaire et n’a jamais lu `~/.ssh`. Les essais couvraient la première utilisation, une clé épinglée, une clé épinglée hachée et une épingle volontairement fausse. Les empreintes de clés d’hôte correspondaient à celles que publient GitHub et GitLab, et sur les deux, une mauvaise épingle a été refusée avec « host key changed » avant le début de l’authentification. Sur ssh-chat, qui accepte n’importe quelle clé publique, la clé jetable s’est connectée et le moteur s’est déconnecté aussitôt sans ouvrir de canal.

**Le bug :** lors de la connexion à ssh-chat, le moteur affichait un HMAC à côté de `chacha20-poly1305`. Ce HMAC est négocié mais jamais utilisé, car les chiffrements AEAD portent leur propre contrôle d’intégrité, et `ssh -v` affiche `<implicit>` pour eux. Montrer un algorithme qui ne protège rien est trompeur dans un affichage de sécurité. Corrigé dans [035a9d1](https://github.com/smodugno/MyTerm/commit/035a9d1), avec des tests.

## Les outils réseau

Les vérifications de ports contre github.com et scanme.nmap.org (un hôte que le projet Nmap fournit à cet effet) ont correctement montré des ports ouverts, fermés et filtrés. L’essai couvrait aussi le DNS en succès et en échec, ping avec réponses et avec perte totale, et un traceroute avec des sauts muets et des sauts à plusieurs routeurs. Aucun bug n’a été trouvé.

## Ce que cela ne couvre pas

Tous les essais ont été faits depuis un seul Mac en IPv4. Telnet n’a pas été testé contre de vrais équipements réseau, et la connexion SSH par mot de passe, les shells, SFTP et les redirections de ports n’ont pas été testés à travers Internet. Le compte rendu liste aussi des suites, comme l’affichage des algorithmes négociés en cas d’échec de connexion et un avertissement pour les serveurs sans échange de clés strict.
