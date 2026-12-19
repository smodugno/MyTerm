---
title: Des tunnels SSH qui font le ménage derrière eux
slug: ssh-tunnels
publish: 2027-02-01
summary: Redirections locales, distantes et SOCKS enregistrées, avec état en direct, loopback par défaut, sans hôte porteur présélectionné ni processus ssh orphelin.
source: aee7f01e4189
---

Les tunnels sont la fonction qu’on configure une fois puis qu’on oublie, jusqu’au jour où un port est soudain occupé ou qu’un vieux `ssh -N` tourne encore depuis la semaine dernière. Le gestionnaire de tunnels de MyTerm est arrivé le 27 novembre 2026, d’abord comme moteur ([387de43](https://github.com/smodugno/MyTerm/commit/387de43)) puis comme onglet ([d2030d9](https://github.com/smodugno/MyTerm/commit/d2030d9)).

## Ce que vous pouvez configurer

Ouvrez l’onglet Tunnels depuis la barre de commandes ou la palette de commandes. Un tunnel est une redirection locale (`-L`), distante (`-R`) ou SOCKS dynamique (`-D`) enregistrée, à travers un serveur SSH. Vous choisissez le serveur en cherchant parmi vos sessions enregistrées, qui affichent chacune leur environnement, ou en tapant `user@host`. Rien n’est présélectionné, si bien qu’un tunnel ne passe jamais discrètement par un hôte de production ([737b696](https://github.com/smodugno/MyTerm/commit/737b696)). Les tunnels peuvent être rangés en groupes.

Chaque tunnel affiche son état en direct : actif, en reconnexion, ou en échec avec la raison. Les cibles web ont un bouton « Open in browser ». Les tunnels continuent de tourner quand vous fermez l’onglet, car le processus qui les exécute n’appartient pas à l’onglet.

## Des réglages par défaut qui vous protègent

- **Loopback par défaut.** Écouter sur le réseau local demande un accord explicite et est signalé comme un risque.
- **Les conflits sont détectés avant le démarrage.** Les adresses d’écoute en double sont signalées, et un port local occupé échoue tout de suite avec un message clair comme « port 8080 on 127.0.0.1 is already in use ».
- **Le démarrage automatique n’utilise jamais un porteur PROD.**
- **Aucun secret dans le fichier.** `tunnels.toml` ne contient aucun mot de passe et est écrit de façon atomique, avec une copie de sauvegarde.

## Comment ça tourne

Le moteur lance le `ssh -N` de votre système avec des arguments structurés (jamais une chaîne de shell), avec `ExitOnForwardFailure`, `BatchMode` et des keepalives. Si la connexion tombe, il se reconnecte avec une attente progressive plafonnée à 60 secondes. Arrêter un tunnel arrête ssh avec tout son groupe de processus. Chaque tunnel a aussi un socket de contrôle privé, si bien que si MyTerm lui-même plante, les processus ssh restants peuvent encore être retrouvés et fermés par ce biais.

L’onglet a été vérifié sur une VM de laboratoire le 27 novembre : la redirection s’est établie, la bannière SSH distante a été lue à travers elle, et après Stop il ne restait aucun processus ssh.

## Des correctifs venus d’un vrai serveur

Un test en laboratoire contre un vrai serveur a fait apparaître trois défauts, corrigés le 28 novembre ([f567c48](https://github.com/smodugno/MyTerm/commit/f567c48)). Taper `user@host` comme porteur fonctionne désormais sans clic supplémentaire. Les libellés des types de tunnel ne débordent plus du formulaire. Et l’erreur pour une clé d’hôte non approuvée dit maintenant quoi faire.

## Limites

Au 28 novembre 2026, les tunnels s’authentifient uniquement par clés ou par l’agent. Un tunnel qui a besoin d’un mot de passe n’est pas encore pris en charge. Sous Windows, le processus fonctionne sans socket de contrôle, et ce chemin n’a pas été vérifié sur une vraie machine. Les sessions RDP et VNC peuvent déjà utiliser ce moteur pour leur option « via SSH », qu’un prochain article présente. La conception est consignée dans [ADR-0005](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0005-tunnels-openssh-runner.md), et l’état est TUN-001 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
