---
title: Copier-coller dans les onglets RDP, et des paquets Linux pour plus de systèmes
slug: rdp-clipboard-and-linux-packages
publish: 2026-11-29
kind: announcement
summary: Texte et fichiers passent dans les deux sens entre votre ordinateur et un onglet RDP. Plus des corrections pour les paquets Linux et le thème High contrast.
source: 8ee8256d808e
---

Ce travail est en relecture et en test ; il arrivera dans la prochaine préversion une fois les relectures terminées. D'abord les nouveautés, ensuite les corrections.

## Nouveautés

### Copier-coller du texte dans les onglets RDP

Le texte passe maintenant dans les deux sens entre votre ordinateur et la session distante ([501154b](https://github.com/smodugno/MyTerm/commit/501154b)).

- Copiez sur votre Mac ou PC, cliquez dans le bureau distant et collez. Sous macOS, **⌘C, ⌘X et ⌘V** fonctionnent aussi dans la session distante ; ils sont envoyés comme Ctrl+C/X/V, comme le fait le client Mac de Microsoft.
- Copiez dans la session distante et collez sur votre ordinateur.
- Votre texte ne part que lorsque le distant le demande pendant que cet onglet a votre clavier ; jusqu'à 1 Mo, jamais tronqué.
- Un distant qui copie quelque chose de lui-même ne peut pas remplacer votre presse-papiers : le texte n'y arrive que juste après votre travail dans l'onglet. Sinon, **Copy remote text** apparaît dans la bande de l'onglet.
- Sur les hôtes de production (PROD), votre texte ne part qu'au collage, et coller plusieurs lignes demande un second appui.

Vérifié à la main avec Windows Server 2022.

### Copier des fichiers vers et depuis les onglets RDP

Les fichiers fonctionnent aussi, dans les deux sens ([e3b3dd9](https://github.com/smodugno/MyTerm/commit/e3b3dd9), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

- **Depuis votre ordinateur :** copiez des fichiers dans le Finder ou l'Explorateur et appuyez sur ⌘V ou Ctrl+V dans un dossier distant. Vous pouvez aussi déposer des fichiers sur le bureau distant ou utiliser **Send files…**. Quand vous quittez l'onglet, les fichiers sont retirés du presse-papiers distant.
- **Depuis le distant :** copiez-y des fichiers ; les petites copies (jusqu'à 256 Mo et 200 fichiers) arrivent dans votre presse-papiers, prêtes à coller dans le Finder ou l'Explorateur. Les plus grosses attendent **Copy to clipboard** ou **Save remote files…**.
- Rien n'est jamais écrasé : un fichier qui existe déjà reçoit un nouveau nom, comme « report (1).pdf ». Les noms dangereux sont ignorés et listés. Les fichiers enregistrés sont marqués comme téléchargés, comme le ferait un navigateur.
- Pas pour les hôtes PROD. Les dossiers ne sont pas encore copiés.

Vérifié avec Windows Server 2022 : deux fichiers dans chaque sens sont arrivés octet pour octet.

### RDP dans un onglet depuis les paquets Linux

Les paquets `.deb`, `.rpm` et AppImage incluent désormais l'assistant RDP, donc RDP dans un onglet fonctionne dès l'installation ([65b0e65](https://github.com/smodugno/MyTerm/commit/65b0e65)). Sur un ordinateur sans client RDP à lui (ni Remmina ni FreeRDP), les sessions RDP s'ouvrent dans un onglet MyTerm au lieu d'afficher une erreur ([1a71b27](https://github.com/smodugno/MyTerm/commit/1a71b27)).

## Corrigé

- **Paquets Linux sur des systèmes plus anciens.** Le `.rpm` ne s'installait pas sur Rocky Linux 9, car le programme demandait une bibliothèque C plus récente que celle de RHEL 9, Debian 12 ou Ubuntu 22.04. Il est maintenant compilé pour ces systèmes et les suivants, et la compilation le vérifie ([388e297](https://github.com/smodugno/MyTerm/commit/388e297)). Vérifié sur Rocky Linux 9.9 : il s'installe et démarre.
- **L'archive Linux portable sur un bureau Ubuntu tout neuf.** Le `.tar.gz` ne démarrait pas, car il manque deux petites bibliothèques de clavier dans une installation Ubuntu normale. L'archive et l'AppImage les embarquent désormais ([e2d7a8a](https://github.com/smodugno/MyTerm/commit/e2d7a8a)).
- **Texte blanc dans le thème High contrast.** Le texte du terminal en blanc pur était dessiné en noir sur noir, si bien que les commandes et presque toute la sortie disparaissaient. Trouvé sous Linux ; tous les systèmes étaient touchés ([c1e37f6](https://github.com/smodugno/MyTerm/commit/c1e37f6)).
- **Deux corrections du presse-papiers trouvées pendant les tests :** une note « files on the remote clipboard » restée périmée, et Save qui interrompait une copie vers le presse-papiers encore en cours ([0ee3695](https://github.com/smodugno/MyTerm/commit/0ee3695), [caf639c](https://github.com/smodugno/MyTerm/commit/caf639c)).

## Pas encore testé

Copier des fichiers depuis une session Windows et les coller dans le Finder, copier-coller avec des serveurs xrdp et GNOME, enregistrer sur des clés USB en FAT ou exFAT, et les très grosses copies.

Vous avez essayé ? Dites-nous ce qui a marché dans une [issue](https://github.com/smodugno/MyTerm/issues).
