---
title: Une journalisation des sessions qui échoue bruyamment
slug: session-logging
publish: 2027-03-08
summary: Journaux par volet en texte ou en brut, horodatage, noms sûrs et rotation, plaque LOG sur la bande et verrouillage de la saisie si l’écriture échoue.
source: d3131f33174b
---

Un journal de session n’est utile que si vous pouvez être sûr qu’il est complet. Le pire journal est celui qui s’est arrêté en silence il y a une heure. La journalisation des sessions de MyTerm est arrivée le 28 novembre 2026 ([8084000](https://github.com/smodugno/MyTerm/commit/8084000) pour le moteur de journalisation, [9d4ab3d](https://github.com/smodugno/MyTerm/commit/9d4ab3d) pour l’application), et elle est conçue pour ne pas échouer en silence.

## L’activer

Pane > « Start or stop logging » (aussi dans la palette de commandes) journalise un volet. Settings > Logging l’active pour chaque nouveau volet. Elle est désactivée par défaut. La journalisation fonctionne pour les shells locaux sur macOS et Linux, et pour les sessions SSH, Telnet et série.

Les réglages :

- **Dossier :** par défaut, le dossier `logs` dans le dossier de données de MyTerm.
- **Modèle de nom de fichier :** `{folder}/{session}_{date}_{time}.log`, également avec `{host}`, `{user}` et `{pid}`. Les caractères interdits par le système deviennent `_`, les noms réservés de Windows sont remplacés, les caractères non ASCII sont conservés, et aucun modèle ne peut pointer hors du dossier des journaux ([f36583c](https://github.com/smodugno/MyTerm/commit/f36583c) a resserré cette règle pour Windows).
- **Plain ou Raw.** Plain, c’est le texte tel que vous l’avez vu, sans séquences d’échappement et avec les retours chariot et retours arrière appliqués. Raw, c’est chaque octet.
- **Horodatage** par ligne en ISO 8601, en heure locale ou en UTC.
- **Rotation** vers un nouveau fichier après 10 Mo, 100 Mo ou 1 Go, toujours en fin de ligne, jamais au milieu.

## Ce qui est journalisé, et ce qui ne l’est pas

Seul ce que le volet **reçoit** est journalisé. Il n’existe aucun chemin pour la saisie, si bien qu’un mot de passe tapé à une invite qui ne l’affiche pas n’atteint jamais le journal. Un test vérifie exactement cela avec un mot de passe tapé à une invite `stty -echo`. Les fichiers de journal sont créés privés (0600, dossiers 0700) et ne sont jamais écrits à travers un lien symbolique. Le mode démo ne journalise jamais.

## Échouer bruyamment

Pendant la journalisation, la bande d’identité affiche **LOG**. Si l’écriture échoue parce que le disque est plein, que l’accès est refusé, que le dossier a été supprimé ou que le disque ne suit pas, la bande passe à **LOG FAILED** avec Retry et Stop, et un avertissement apparaît et reste jusqu’à ce que vous le fermiez.

Pour le travail audité, il y a « Lock input if logging fails ». Quand c’est activé, rien de ce que vous tapez ou collez n’atteint la session tant que la journalisation ne fonctionne pas à nouveau ou que vous ne l’arrêtez pas, si bien que vous ne pouvez pas continuer à travailler sur un hôte pendant que le journal a un trou.

Le terminal n’attend jamais le disque. La session confie la sortie à une file bornée de 8 Mio, et un fil séparé l’écrit. Si le disque se bloque au point de remplir la file, c’est aussi signalé comme un échec. Un test avec un allocateur qui compte vérifie que la journalisation n’alloue rien par bloc une fois lancée.

## Pas encore fait

Au 28 novembre 2026, les shells locaux sous Windows ne peuvent pas encore être journalisés ; la commande le dit. La journalisation n’a pas été vérifiée à l’exécution sous Windows ou Linux, un vrai disque plein n’a pas été testé (seulement une erreur injectée), et il n’existe pas encore de benchmark de performance sous forte sortie. Le fait d’imposer la journalisation sur les volets de production existe dans le code, mais aucun fichier de règles n’existe encore pour l’activer. État : TERM-014 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
