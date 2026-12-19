---
title: Redirection X11, un onglet de clés SSH et des téléchargements qui démarrent sur un système neuf
slug: x11-forwarding-and-ssh-keys
publish: 2026-11-30
kind: announcement
summary: X11 dans les deux moteurs SSH, un onglet de clés SSH qui les génère et les déploie, une préversion à chaque fusion, et des correctifs Windows et macOS.
source: a97b0713b782
---

Tout ceci est arrivé dans main le 30 novembre 2026. Les nouveautés sont des premières étapes, marquées partielles. La redirection X11, l’onglet de clés SSH et les correctifs SFTP entrent dans la prochaine préversion ; les autres correctifs sont déjà dans la [préversion](/download) du 30 novembre.

## Ajouté

### Redirection X11

Les réglages Advanced d’une session ont **X11 forwarding** et, en dessous, **Trusted X11** ([#50](https://github.com/smodugno/MyTerm/pull/50)).

- Par défaut, le mode est non fiable : les programmes X distants sont limités par l’extension X SECURITY, jamais rendus fiables en douce.
- Les deux moteurs SSH le gèrent ; l’intégré vérifie un cookie aléatoire sur chaque connexion X en amont de votre serveur X.
- MyTerm trouve votre serveur X (XQuartz, Xorg, XWayland, WSLg, VcXsrv, X410). Sans lui, le volet dit pourquoi.
- Rendre fiable une session PROD demande un second Save.

Vérifié à la main de macOS avec XQuartz vers Ubuntu, et en CI avec les deux moteurs face à OpenSSH et Xvfb réels. [Détails](https://github.com/smodugno/MyTerm/blob/main/docs/user/X11_FORWARDING.md).

### Clés SSH et hôtes connus

**Tools → SSH keys and known hosts** ([#51](https://github.com/smodugno/MyTerm/pull/51)) :

- **Keys** : les clés de `~/.ssh` : type, empreintes, expiration des certificats et problèmes, comme un `.pub` qui ne correspond pas à sa clé privée. La clé privée n’est jamais affichée ni copiée.
- **Generate** : de nouvelles clés Ed25519, ECDSA ou RSA. Les fichiers existants ne sont jamais écrasés.
- **Agent** : les clés que détient votre ssh-agent ou Pageant.
- **Known hosts** : filtrer et supprimer des entrées. Vous confirmez en tapant la fin de l’empreinte ; les autres lignes ne changent pas.
- **Deploy…** ajoute une clé publique au `authorized_keys` d’un hôte par un onglet SSH ouvert, sans nouvelle connexion ([#52](https://github.com/smodugno/MyTerm/pull/52)). La carte montre d’abord le compte et la clé d’hôte ; le fichier n’est jamais réécrit. Onglets du moteur intégré seulement.

### Builds et projet

- Chaque fusion dans main publie une préversion non signée, seulement si les huit paquets passent leurs vérifications ([#56](https://github.com/smodugno/MyTerm/pull/56)). La mise à jour intégrée ne les propose jamais.
- Le nom MyTerm est réservé dans le Microsoft Store et le paquet Store est construit ([#44](https://github.com/smodugno/MyTerm/pull/44), [#45](https://github.com/smodugno/MyTerm/pull/45)). Il n’est pas encore soumis.
- Une étude des utilisateurs a ajouté 10 fonctionnalités à la liste ([#47](https://github.com/smodugno/MyTerm/pull/47)) ; la documentation est à jour ([#49](https://github.com/smodugno/MyTerm/pull/49)).

## Corrigé

- **Les téléchargements Windows ne démarraient pas sur un Windows neuf** (« VCRUNTIME140.dll was not found »). Le runtime C est de nouveau statique, et le build le vérifie ([#48](https://github.com/smodugno/MyTerm/pull/48)). Vérifié sur Windows Server 2022 avec `--self-check`.
- **macOS disait les téléchargements « endommagés ».** L’application entière est signée ad hoc ; macOS affiche son avertissement habituel « impossible de vérifier » ([#54](https://github.com/smodugno/MyTerm/pull/54)).
- **La dictée et la saisie synthétique dans les onglets RDP** arrivaient en lettres isolées dans les consoles Windows. Vérifié en direct contre Windows Server 2022 ([#46](https://github.com/smodugno/MyTerm/pull/46)).
- **SFTP sur liens lents** n’échoue plus en « Timeout » en plein transfert, et Cancel agit sur un lien bloqué. Les envois à 50 ms émulées sont passés de 6,4 à 22,3 Mio/s ([#55](https://github.com/smodugno/MyTerm/pull/55)).
- Le moteur SSH intégré refuse les canaux ouverts par le serveur sans demande de MyTerm ([#50](https://github.com/smodugno/MyTerm/pull/50)).
- La ligne « .. », les colonnes alignées du panneau Files et le retour à la ligne de la page d’accueil n’arrivent dans un téléchargement qu’avec la préversion du 30 novembre ([80e4ddb](https://github.com/smodugno/MyTerm/commit/80e4ddb), [ef9d779](https://github.com/smodugno/MyTerm/commit/ef9d779)).
- Un test X11 instable en CI ([#59](https://github.com/smodugno/MyTerm/pull/59)).

**En revue :** liens dans le terminal, menu d’onglet, réglages de journalisation, ZMODEM et mots de passe mémorisés.

## Pas encore testé

Windows 10 et 11 sur poste de travail (seulement Windows Server), et les paquets Linux à la main. SFTP sur un vrai lien WAN ou depuis Windows. X11 depuis des clients Windows ou Linux. L’onglet de clés SSH sous Windows et à l’écran. Deploy contre des équipements réseau. L’avertissement macOS à l’écran. La certification du Microsoft Store.

Vous l’avez essayé ? Dites-nous ce qui a marché dans un [ticket](https://github.com/smodugno/MyTerm/issues).
