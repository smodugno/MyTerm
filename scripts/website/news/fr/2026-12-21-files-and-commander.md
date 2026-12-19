---
title: Files et le Commander à deux panneaux
slug: files-and-commander
publish: 2026-12-21
summary: SFTP sur la connexion du terminal, des transferts vérifiés avant d’être déclarés terminés, et un Commander à deux panneaux aux touches de Total Commander.
source: f5ae291d08c0
---

Quand vous ouvrez un onglet SSH dans MyTerm, le panneau Files à côté passe par la même connexion : pas de seconde authentification et pas de seconde question sur la clé d’hôte. Cet article explique comment cela fonctionne et ce que « terminé » veut dire pour un transfert.

## Files sur la connexion de l’onglet

La première version est arrivée le 27 novembre 2026 et utilisait le socket de contrôle de l’OpenSSH du système ([6001002](https://github.com/smodugno/MyTerm/commit/6001002)). Le 28 novembre, elle a aussi gagné le moteur SSH intégré, où SFTP s’ouvre comme un nouveau canal sur la connexion de l’onglet ([588d0bf](https://github.com/smodugno/MyTerm/commit/588d0bf)). Si ce canal échoue, seul Files le signale et propose Reconnect. Le terminal continue de fonctionner.

Files s’ouvre aussi tout seul désormais. Dès que le shell d’un onglet SSH est prêt, MyTerm tente discrètement SFTP. Sur un serveur Linux ou Unix, le panneau s’ouvre sur votre dossier personnel. Sur un commutateur, un routeur ou un pare-feu sans SFTP, il reste fermé, sans erreur. Si vous l’ouvrez à la main sur un tel équipement, il affiche « This device has no SFTP ». View > « Open Files automatically » désactive ce comportement.

Le panneau est lié à un hôte et à une identité explicites. Il ne devine jamais où vous êtes d’après le texte de l’invite.

## Ce que signifie un transfert terminé

Un transfert n’est annoncé comme terminé qu’après avoir été vérifié ([b58a6f4](https://github.com/smodugno/MyTerm/commit/b58a6f4), [f7290fc](https://github.com/smodugno/MyTerm/commit/f7290fc)) :

1. Les données vont dans un nouveau fichier temporaire caché, au nom aléatoire, à côté de la cible. Un fichier existant n’est jamais écrit.
2. La taille et la date de modification sont vérifiées. La vérification SHA-256 est activée par défaut : elle lance `sha256sum` ou `shasum` sur la même connexion, avec le chemin sur stdin et jamais sur la ligne de commande.
3. Ce n’est qu’ensuite que le fichier prend sa place. Un nouveau nom ne peut pas écraser un fichier apparu entre-temps, et un remplacement conserve les permissions de l’ancien fichier.

Si la cible existe, une carte nomme l’hôte et le chemin complet, avec la taille et la date des deux côtés. Elle propose Skip, Rename, Newer only et Overwrite, avec « apply to all » pour le lot ([101c56d](https://github.com/smodugno/MyTerm/commit/101c56d)). Les dossiers sont copiés avec tout leur contenu, les liens ne sont jamais suivis, et le parcours s’arrête à 100 000 éléments ou 64 niveaux en le disant ([170bbf8](https://github.com/smodugno/MyTerm/commit/170bbf8)).

## Le Commander

Le 28 novembre est arrivé Tools > « Open in Commander » ([f6e63d2](https://github.com/smodugno/MyTerm/commit/f6e63d2)). Il ouvre un onglet avec cet ordinateur à gauche et le serveur à droite, via la connexion existante de l’onglet SSH. Les touches sont celles de Total Commander : Tab change de panneau, F5 copie, F6 déplace, F7 crée un dossier, F8 supprime et F2 renomme. Vous pouvez aussi glisser des fichiers d’un panneau à l’autre.

Chaque copie, déplacement et suppression affiche une carte qui nomme les deux côtés, et en production il faut un second appui. Un déplacement ne supprime chaque original qu’après la vérification de sa copie. Une suppression locale va à la corbeille sur macOS 15 et plus récent, et sous Linux quand `gio` est installé. Ailleurs, la carte indique que la suppression est définitive. Files et le Commander partagent une seule file de transferts, et chacun prend son environnement de son propre volet ([01089ff](https://github.com/smodugno/MyTerm/commit/01089ff)).

## Limites

Au 28 novembre 2026, SFTP sous Windows nécessite le moteur intégré, et personne n’a encore vérifié le Commander à l’œil sous Windows ou Linux. Les fonctions de transfert sont marquées partielles (SFTP-001, SFTP-005 et XFER-002 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)).
