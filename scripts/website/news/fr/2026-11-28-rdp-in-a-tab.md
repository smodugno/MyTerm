---
title: RDP dans un onglet : la première version expérimentale
slug: rdp-in-a-tab
publish: 2026-11-28
kind: announcement
summary: MyTerm peut désormais afficher un bureau Windows dans son propre onglet, à côté de vos sessions SSH. Expérimental et désactivé par défaut.
source: e29a2f39fafd
---

Jusqu’ici, une session RDP s’ouvrait dans le client du système (Windows App sur macOS, `mstsc` sous Windows, FreeRDP ou Remmina sous Linux). C’est toujours le cas par défaut. Nouveau : le bureau distant peut s’ouvrir **dans un onglet MyTerm**, avec la même bande d’identité et les mêmes règles de clavier qu’un volet SSH.

C’est expérimental : activez-le dans **Settings → Remote desktop → "Open RDP sessions in a tab"**, ou par session avec **"Open in: MyTerm tab"** dans l’éditeur.

## Comment ça marche

Le protocole RDP est pris en charge par [IronRDP](https://github.com/Devolutions/IronRDP), implémentation open source en Rust, dans un **processus auxiliaire distinct pour chaque onglet** ([9c6d93e](https://github.com/smodugno/MyTerm/commit/9c6d93e), [13243c1](https://github.com/smodugno/MyTerm/commit/13243c1)). Un serveur qui fait planter ce processus ne coûte que cet onglet. Ce qu’il transmet est traité comme non fiable, et il s’arrête avec MyTerm.

Seules les zones modifiées sont redessinées, rien tant que l’onglet est masqué, et le bureau suit la taille de la fenêtre si le serveur le permet. Cliquez dedans pour lui donner le clavier ; ⌘; (macOS) ou Ctrl+Shift+Space le reprend. **Ctrl+Alt+Del** et **Disconnect** sont dans la bande.

## Le certificat d’abord, le mot de passe ensuite

- MyTerm vérifie lui-même le certificat du serveur, avec le vérificateur du client FTPS. À la première connexion, vous voyez le certificat, son empreinte SHA-256 et pourquoi il n’est pas approuvé, et **rien n’a encore été envoyé**. Vous l’approuvez pour cet hôte et ce port, et il est épinglé. S’il change ensuite, c’est un arrêt net, même si le nouveau est signé par une autorité de confiance.
- **Le mot de passe n’est demandé qu’une fois le certificat accepté**, une fois par connexion, et uniquement dans l’authentification au niveau du réseau (NLA).
- La NLA est exigée par défaut. Une session peut autoriser explicitement TLS sans NLA : alors **aucun mot de passe n’est envoyé** et vous vous connectez sur l’écran d’ouverture de session de Windows. L’ancien mode « Standard RDP Security » n’est jamais proposé.
- **"Remember this password in the keychain"** est désactivé par défaut. Coché, il n’enregistre le mot de passe qu’après une connexion NLA réussie, comme identifiant nommé pour cet hôte seul. Si le serveur refuse ensuite un mot de passe enregistré, MyTerm vous le redemande ; il ne réessaie jamais seul, pour qu’un mot de passe périmé ne bloque pas un compte.
- Une session de production demande un second appui sur Connect.

Deux séries de correctifs de sécurité ont précédé l’intégration ([a958f58](https://github.com/smodugno/MyTerm/commit/a958f58), [7794d4e](https://github.com/smodugno/MyTerm/commit/7794d4e)) : les octets en clair avant le chiffrement sont refusés, et un mot de passe ne peut atteindre que la connexion qui l’a demandé.

## Ce qui a été testé

- En CI à chaque modification : contre un vrai serveur **xrdp** sous Linux et des serveurs factices qui tentent d’abaisser la sécurité.
- À la main le 28 novembre 2026 : de macOS vers **Windows Server 2022** via NLA. Carte du certificat, bureau, souris, clavier, redimensionnement, Ctrl+Alt+Del et Disconnect ont fonctionné. Deux bugs de clavier, en cours de correction : un texte saisi sans touche physique (dictée, outils de saisie automatique) arrivait sous la mauvaise lettre, et une touche se perdait dans une rafale rapide.
- Pas encore testé : l’onglet sur les bureaux Windows et Linux, et le coût d’une image sur un bureau chargé.

## Ce qui manque encore

Presse-papiers, partage de disques et d’imprimantes, son, plusieurs écrans, RD Gateway, reconnexion automatique, et RDP par un tunnel SSH dans l’onglet (une session tunnelisée s’ouvre pour l’instant dans le client du système). Les paquets `.deb`, `.rpm`, AppImage et `.msi` recevront ensuite le processus auxiliaire ; en attendant, ils proposent le client du système.

Essayé ? Dites-nous ce qui a marché dans un [ticket](https://github.com/smodugno/MyTerm/issues).
