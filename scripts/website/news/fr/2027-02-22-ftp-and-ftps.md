---
title: Un client FTP et FTPS qui ne rétrograde jamais
slug: ftp-and-ftps
publish: 2027-02-22
summary: Le moteur FTP/FTPS de MyTerm : TLS exigé sauf FTP en clair demandé, aucune injection de commande par les noms de fichiers, vérification honnête.
source: c8ddc840591a
---

FTP est ancien, mais bien des appareils et hébergeurs le parlent encore. Le 28 novembre 2026, MyTerm a reçu son propre client FTP et FTPS, écrit sur tokio et rustls plutôt que sur une bibliothèque FTP existante. Les raisons sont dans [ADR-0007](https://github.com/smodugno/MyTerm/blob/main/docs/architecture/adr/ADR-0007-ftp-own-client.md).

D’abord, l’état des choses. **Au 28 novembre 2026, c’est un moteur, pas une fonction sur laquelle vous pouvez cliquer.** Il est branché sur le même moteur de transfert que SFTP, mais l’application n’a pas encore de session FTP.

## Le cœur du protocole

Le cœur est arrivé dans [d51e6f4](https://github.com/smodugno/MyTerm/commit/d51e6f4), avec 33 tests unitaires et 16 tests contre un faux serveur FTP/FTPS en processus.

- **FTPS explicite, sans retour en arrière.** AUTH TLS, puis PBSZ 0 et PROT P, sont obligatoires. Si le serveur refuse TLS, la connexion se ferme avant l’envoi du mot de passe. Le FTP en clair n’existe que comme mode « unencrypted » explicite.
- **Des certificats vérifiés par le système.** Un certificat auto-signé est affiché avec son sujet, ses noms, sa validité et son SHA-256, pour l’approuver pour cet hôte et ce port. Un certificat modifié est un arrêt net. Les connexions de données réutilisent la session TLS de la connexion de contrôle et doivent présenter le même certificat.
- **Aucune injection par les noms.** Un nom de fichier contenant un saut de ligne est refusé au lieu de devenir une seconde commande, et LIST ne prend jamais de chemin en argument.
- **Aucune confiance dans l’adresse du serveur.** EPSV passe en premier. Dans une réponse PASV, l’adresse est ignorée au profit du serveur auquel vous vous êtes réellement connecté.
- Les mots de passe n’apparaissent jamais dans les erreurs ni les journaux, et les noms non UTF-8 restent intacts.

## Une vérification honnête

La partie FTP ([0f61028](https://github.com/smodugno/MyTerm/commit/0f61028)) utilise les mêmes fichiers temporaires, questions de conflit et copies de dossiers que SFTP. FTP peut promettre moins que SFTP, et le moteur le dit au lieu de faire semblant :

- un envoi est « vérifié par le nom », car FTP n’a pas de descripteurs de fichiers ouverts à contrôler ;
- il n’est « vérifié SHA-256 » que sur les serveurs qui proposent `HASH SHA-256` ou `XSHA256`, jamais MD5 ni CRC ; sinon il est « vérifié par la taille » ;
- sur un serveur qui ne sait pas du tout renommer de fichiers, un envoi s’arrête avant d’écrire quoi que ce soit et demande avant d’écrire le fichier à sa place. Il ne le fait jamais de lui-même.

## Serveurs publics

Le même jour, une sonde en lecture seule a effectué une connexion anonyme, un listage, SIZE, MDTM et un petit téléchargement contre des miroirs publics ([925704f](https://github.com/smodugno/MyTerm/commit/925704f) ; résultats dans [FTP_INTEROP_2026-11-28.md](https://github.com/smodugno/MyTerm/blob/f9b76f6e4d3b69458f12ea57a6480626d7d6d765/docs/testing/FTP_INTEROP_2026-11-28.md)). Le FTPS explicite a fonctionné de bout en bout sur un serveur, avec TLS 1.3 sur les deux connexions. Le FTP en clair a fonctionné sur quatre serveurs, avec MLSD et l’ancien LIST. Les serveurs sans TLS ont été quittés avant le mot de passe. Un serveur fait échouer la négociation avec tous les clients ; le message dit désormais que le serveur l’a interrompue et qu’aucun mot de passe n’a été envoyé.

Une suite de cet essai est devenue un correctif ([3d75aac](https://github.com/smodugno/MyTerm/commit/3d75aac)). Une première adresse morte, comme une IPv6 muette, coûtait tout le délai de 15 secondes. Les tentatives de connexion démarrent désormais à 250 ms d’intervalle, à la manière de la RFC 8305, et la première qui aboutit l’emporte.

## Pas encore fait

Restent ouverts : la session FTP dans l’application, les envois testés sur de vrais serveurs (les miroirs publics sont en lecture seule, des conteneurs de test sont donc prévus), et les vérifications sous Windows et Linux. État : PROTO-006 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
