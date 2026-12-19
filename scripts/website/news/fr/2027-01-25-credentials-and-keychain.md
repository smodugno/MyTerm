---
title: Les identifiants vivent dans le trousseau du système, nulle part ailleurs
slug: credentials-and-keychain
publish: 2027-01-25
summary: Identifiants nommés stockés seulement dans Trousseau, le Gestionnaire d’identification ou Secret Service, règles strictes d’envoi, CLI de gestionnaires.
source: ee3c5684a803
---

Un terminal qui garde des mots de passe doit répondre à deux questions : où ils sont gardés, et quand ils ont le droit de sortir. Les réponses de MyTerm sont arrivées le 27 novembre 2026.

## Où : le magasin de secrets du système, sans solution de repli

La crate vault ([033d0b0](https://github.com/smodugno/MyTerm/commit/033d0b0)) stocke les secrets dans le Trousseau macOS (sous forme d’éléments non synchronisés), le Gestionnaire d’identification Windows ou le Secret Service de Linux. Il n’y a de repli vers un fichier sur aucun système. Sans service de secrets sur un bureau Linux, MyTerm signale que le magasin est indisponible et n’enregistre rien. En mémoire, un secret est effacé à la libération et masqué au débogage. La décision est consignée dans [ADR-0003](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0003-vault-keychain.md).

Un identifiant a un nom, un login et une **portée d’hôtes** : les hôtes pour lesquels il peut servir. La portée est stockée dans l’enregistrement du trousseau lui-même ; le fichier de réglages en clair ne garde qu’un index des noms. L’onglet Credentials ajoute, modifie et supprime les identifiants et compte les sessions qui utilisent chacun. Les secrets se saisissent dans des champs masqués, effacés juste après usage et plus jamais affichés ([7285d3c](https://github.com/smodugno/MyTerm/commit/7285d3c)). Dans l’éditeur de session, « Sign in with » choisit les clés SSH et l’agent, ou un identifiant nommé.

## Quand : les mots de passe enregistrés à la connexion

Sur les onglets qui utilisent le moteur SSH intégré, un mot de passe enregistré n’est envoyé pour vous que si toutes ces conditions sont réunies ([c767083](https://github.com/smodugno/MyTerm/commit/c767083)) :

- c’est l’invite de mot de passe de l’hôte cible lui-même, jamais celle d’un hôte de rebond et jamais une question keyboard-interactive ;
- l’hôte, le port et l’utilisateur correspondent à la portée de l’identifiant ;
- la clé d’hôte est déjà connue, si bien que la première connexion à une nouvelle clé ne reçoit jamais un mot de passe enregistré ;
- il n’a pas encore été envoyé sur cette connexion.

S’il est refusé, l’identifiant est marqué refusé et n’est plus jamais renvoyé. Vous obtenez la carte de mot de passe habituelle, avec une note indiquant que le mot de passe enregistré pour cet identifiant a été refusé. Les identifiants marqués « Confirm before use » demandent d’abord confirmation dans le volet.

## Les gestionnaires de mots de passe

Un identifiant peut aussi pointer vers 1Password (une référence `op://`), Bitwarden (un identifiant d’élément, avec une session `bw unlock` existante) ou KeePassXC (un fichier `.kdbx` et une entrée). MyTerm ne demande jamais le mot de passe maître d’un gestionnaire de mots de passe. Le mot de passe de la base KeePassXC ne va qu’à `keepassxc-cli`, sur son entrée standard ([b6ad532](https://github.com/smodugno/MyTerm/commit/b6ad532)).

La CLI de l’éditeur est traitée comme remplaçable à votre insu ([b823ba1](https://github.com/smodugno/MyTerm/commit/b823ba1)). Son fichier et ses dossiers doivent vous appartenir ou appartenir à root, et ne doivent pas être modifiables par d’autres. Son identité est épinglée et vous est montrée une fois pour confirmation, et tout changement bloque l’exécution suivante. Elle tourne avec un environnement minimal, hors du fil d’interface, avec un délai. Les secrets sont récupérés au besoin, jamais mis en cache, et un échec ne se rabat jamais sur un autre. Le bouton Test dit seulement « OK, a secret was received ».

## L’état réel

Au 28 novembre 2026 : les identifiants des gestionnaires de mots de passe ne sont pas encore utilisés à la connexion, et l’application le dit. Ils n’ont pas été essayés avec les vraies CLI, et ils sont désactivés sous Windows. Les magasins de secrets Windows et Linux sont compilés en CI mais n’ont pas encore été vérifiés sur un vrai bureau. Voir VAULT-001, VAULT-101 et VAULT-102 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
