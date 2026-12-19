---
title: Premier lancement sur un Windows Server vierge, et les deux bugs trouvés
slug: first-run-on-clean-windows
publish: 2027-03-22
summary: La première version de MyTerm sur un Windows Server 2022 neuf ne démarrait pas. Pourquoi la CI ne le voyait pas, la correction et ce qui a été vérifié.
source: bfd76180a56d
---

MyTerm est compilé pour Windows à chaque exécution de la CI. Mais compiler n’est pas la même chose que tourner sur une machine que personne n’a préparée pour le développement. Le 28 novembre 2026, une préversion non signée issue de la CI a été copiée sur une machine virtuelle Windows Server 2022 vierge du laboratoire. Elle a trouvé deux bugs immédiatement.

## Bug 1 : « VCRUNTIME140.dll was not found »

L’application ne démarrait pas du tout. L’exécutable était lié au runtime C de Microsoft sous forme de DLL séparée, et un Windows Server vierge n’a pas ce redistribuable installé.

Pourquoi la CI ne l’a-t-elle pas détecté ? La CI exécutait déjà une vérification de lancement, `MyTerm --version`, sous Windows. Mais les runners Windows de GitHub ont le redistribuable Visual C++ préinstallé, si bien que la vérification passait sur une machine qui ne pouvait pas montrer le problème.

## Bug 2 : une fenêtre de console

Le second bug était esthétique mais agaçant. Une fenêtre de console noire s’ouvrait à côté de l’application, car l’exécutable était compilé comme un programme console.

## La correction

Les deux ont été corrigés le jour même dans [ae3070e](https://github.com/smodugno/MyTerm/commit/ae3070e) :

- Le runtime C est désormais lié statiquement sous Windows, réglé dans `.cargo/config.toml`. Les tâches de CI et de release passent explicitement la même option, car définir `RUSTFLAGS` dans une tâche remplace les options du fichier de configuration.
- Les versions de type release utilisent le sous-système graphique de Windows, si bien qu’aucune console ne s’ouvre.
- La tâche de CI desktop **échoue désormais si `MyTerm.exe` importe encore `VCRUNTIME140.dll`**. C’est une vérification qui ne dépend pas de ce que le runner a installé.

La préversion défectueuse est toujours sur GitHub Releases, marquée comme cassée sur un Windows vierge. La version corrigée est [preview-ae3070e](https://github.com/smodugno/MyTerm/releases/tag/preview-ae3070e), qui dit clairement qu’il s’agit d’une version de test non signée et non d’une release.

## Ce qui a été vérifié ensuite

La préversion corrigée a été lancée sur la même VM ([f8e6b01](https://github.com/smodugno/MyTerm/commit/f8e6b01) consigne le résultat). Windows SmartScreen a averti d’un éditeur inconnu, ce qui est attendu pour une version non signée. MyTerm a démarré sur la page Hosts du premier lancement. Un onglet PowerShell local a fonctionné via ConPTY, avec une invite et une saisie opérationnelle.

C’est tout ce qui a été vérifié sur cette machine. Au 28 novembre 2026, SSH et RDP depuis la version Windows, l’installateur MSI et une machine Linux vierge n’ont **pas** été vérifiés à la main. Ils sont listés comme ouverts sous APP-102 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).

## Les conventions Windows déjà en place

Une partie du travail sur Windows est arrivée plus tôt, le 27 novembre ([c850b28](https://github.com/smodugno/MyTerm/commit/c850b28)). Les raccourcis de l’application utilisent Ctrl+Shift pour que Ctrl+lettre reste au shell, Alt+1 à 9 change d’onglet, et Shift+Insert et Ctrl+Insert collent et copient. Le shell local est PowerShell, et l’OpenSSH du système vient de System32. Un test analyse chaque raccourci, après qu’un mauvais raccourci a fait planter l’application au démarrage. Le sélecteur de shell local liste aussi PowerShell 7 et 5, cmd, Git Bash, MSYS2, Cygwin et les distributions WSL ([5c7f4b9](https://github.com/smodugno/MyTerm/commit/5c7f4b9)). Sous Windows, les nouvelles sessions SSH utilisent par défaut le moteur intégré, car l’OpenSSH fourni ne sait pas partager une connexion entre plusieurs volets.

La leçon est simple : une vérification de lancement en CI prouve que le binaire tourne sur un runner de CI, et rien de plus. La vraie vérification, c’est une machine vierge.
