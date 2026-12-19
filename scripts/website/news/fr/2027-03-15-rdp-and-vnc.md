---
title: RDP et VNC : un onglet RDP intégré par défaut, le client du système si vous le choisissez
slug: rdp-and-vnc
publish: 2027-03-15
summary: Par défaut, RDP s’ouvre dans un onglet MyTerm, avec presse-papiers et certificat épinglé. VNC, et RDP au choix, s’ouvrent dans le client du système.
source: 48e5c561b919
---

Qui administre des serveurs gère rarement du Linux seul. MyTerm enregistre les sessions RDP et VNC à côté des sessions SSH. Depuis le 2 décembre 2026, une session RDP s’ouvre par défaut **dans un onglet MyTerm**, si bien qu’un Mac n’a besoin d’aucune application Microsoft ([#93](https://github.com/smodugno/MyTerm/pull/93)). Le client de votre système reste à un réglage près. Cet article décrit l’état à RC1, le 3 décembre 2026, plus les correctifs qui ont suivi.

## RDP dans un onglet, par défaut

L’onglet affiche le bureau distant avec le même bandeau d’identité et les mêmes règles de clavier qu’un volet SSH ([premier article](/news/rdp-in-a-tab)).

- Le protocole est géré par [IronRDP](https://github.com/Devolutions/IronRDP) dans un processus auxiliaire distinct par onglet : un serveur défaillant ne coûte qu’un onglet.
- MyTerm vérifie lui-même le certificat du serveur. À la première connexion, vous le voyez avec son empreinte SHA-256 avant que quoi que ce soit ne soit envoyé ; il est ensuite épinglé, et un certificat modifié bloque net la connexion.
- Windows authentifie avec Network Level Authentication (NLA). Les serveurs sans NLA, comme xrdp, fonctionnent aussi : la première fois, une carte demande confirmation avant qu’un mot de passe ne parte protégé par le seul TLS. L’ancienne Standard RDP Security n’est jamais proposée ([#28](https://github.com/smodugno/MyTerm/pull/28)).
- Le pipeline graphique qu’utilisent les serveurs Windows et GNOME récents est pris en charge, avec repli sur les graphismes bitmap classiques. H.264 n’est pas compilé.
- Texte et fichiers passent dans les deux sens par le presse-papiers ([#74](https://github.com/smodugno/MyTerm/pull/74)) ; depuis RC1, les gros fichiers affichent leur progression ou disent pourquoi ils ont échoué ([#103](https://github.com/smodugno/MyTerm/pull/103)).
- Deux sessions vers un même hôte sur des ports différents ont des onglets distincts ([#100](https://github.com/smodugno/MyTerm/pull/100)). Après RC1, le bureau se redessine aussi après un redimensionnement ([#97](https://github.com/smodugno/MyTerm/pull/97)), et les noms d’utilisateur avec des espaces fonctionnent ([#117](https://github.com/smodugno/MyTerm/pull/117)).

Testé à la main depuis macOS contre Windows Server 2022, et dans la CI contre xrdp, redimensionnements compris. Pas encore disponibles : le partage de lecteurs et d’imprimantes, l’audio, les écrans multiples, RD Gateway et la reconnexion automatique.

## Le client du système, si vous le choisissez

**Settings → Remote desktop → RDP client** bascule entre Built-in et System app, et chaque session a son propre choix **Open in**. Une session via un tunnel SSH utilise toujours le client du système, car l’onglet ne sait pas encore passer par un tunnel. Le VNC s’ouvre toujours dans la visionneuse du système ; il n’y a pas encore de VNC intégré.

| | RDP | VNC |
|---|---|---|
| macOS | Windows App via un fichier `.rdp` temporaire ; FreeRDP de Homebrew si aucune application Microsoft n’est installée | Partage d’écran (`vnc://`) |
| Windows | `mstsc.exe` | TigerVNC, RealVNC, TightVNC ou UltraVNC |
| Linux | Remmina ou FreeRDP | `vncviewer` ou Remmina |

Si l’application du système est choisie mais qu’aucune n’est installée, une session RDP directe s’ouvre à la place dans l’onglet, avec une note.

**Aucun mot de passe n’est jamais écrit ni transmis au client.** Le fichier `.rdp` ne contient que l’adresse, le nom d’utilisateur et le mode d’écran. Il se trouve dans un dossier privé (0700, le fichier 0600) et est supprimé après le lancement ([86c81bb](https://github.com/smodugno/MyTerm/commit/86c81bb)). Les sessions de production demandent une seconde ouverture. Les lancements sous Windows et Linux sont couverts par des tests unitaires des arguments générés, mais pas encore vérifiés sur de vraies machines.

Dites-nous ce qui marche avec vos serveurs dans [GitHub Discussions](https://github.com/smodugno/MyTerm/discussions).
