---
title: La coloration de la sortie : Standard, Rich et un garde-fou de contraste
slug: output-colouring
publish: 2027-01-11
summary: MyTerm colore erreurs, avertissements et changements d’état dans la sortie brute du terminal. Deux profils, sévérités syslog réseau, couleurs lisibles.
image: assets/crops/highlight-detail.png
image_alt: Journal de terminal local avec erreurs, avertissements et changements d’état mis en évidence.
image_full: assets/shots1120/terminal-highlight-dark.png
image_caption: La coloration de la sortie dans un terminal local. Données de démonstration fictives.
source: fc376a57b5eb
---

Une bonne partie de ce que les ingénieurs réseau et système lisent toute la journée est du texte sans couleur : syslog, commandes `show`, journaux de services. MyTerm peut colorer cette sortie selon son sens. La première partie est arrivée le 28 novembre 2026 ([d0bad0f](https://github.com/smodugno/MyTerm/commit/d0bad0f), sur le moteur de règles de [5391e01](https://github.com/smodugno/MyTerm/commit/5391e01)), et les profils ont suivi le même après-midi.

## Ce qui est coloré, et ce qui ne l’est pas

Le réglage se trouve dans Settings > Terminal > Highlight output, activé par défaut. Trois règles l’empêchent de gêner :

- Seul le texte que le serveur a laissé dans la couleur par défaut est touché. Si un programme colore sa propre sortie, ses couleurs l’emportent.
- Rien n’est dessiné dans les programmes plein écran (l’écran alternatif), si bien que `vim`, `htop` et `less` restent comme d’habitude.
- Ce n’est qu’une décoration à l’écran. Le texte copié et les journaux de session sont inchangés.

## Deux profils

La première version marquait trop de choses. Sur un corpus de 101 lignes d’exemple, elle dessinait environ 160 zones colorées pour 100 lignes. Tout devient alors une alarme. Le 28 novembre, les règles ont été réparties en profils ([5662d75](https://github.com/smodugno/MyTerm/commit/5662d75), [27d72c6](https://github.com/smodugno/MyTerm/commit/27d72c6)) :

- **Standard** (par défaut) : erreurs, avertissements, passages à up ou established, et horodatages discrets. 59 zones pour 100 lignes sur le même corpus.
- **Rich** (Settings > Terminal > Rich colouring) : ajoute les adresses IPv4 et IPv6, les adresses MAC, les noms d’interfaces comme `Gi0/1`, `eth0` ou `ae1.100`, les URL et les mots de succès génériques. 150 zones pour 100 lignes.

Les mots de routine ont cessé d’être des alarmes : `idle`, `notice`, `blocked`, `drop`, un `down` isolé et `0 errors` ne sont plus peints en rouge.

Pour les équipements réseau, les balises syslog Cisco et Arista de la forme `%FACILITY-SEVERITY-MNEMONIC` sont lues selon leur sévérité : 0 à 3 sont des erreurs, 4 un avertissement, 5 à 7 restent neutres ([90ccea3](https://github.com/smodugno/MyTerm/commit/90ccea3)). Le déclencheur a été un `%LINK-3-UPDOWN` affiché sans couleur à l’écran.

## Le garde-fou de contraste

Les couleurs ne sont pas figées. Chaque sens (erreur, avertissement, succès, adresse, interface, URL) correspond à l’une des couleurs ANSI du schéma du terminal lui-même, si bien qu’un schéma personnalisé reste cohérent. Avant d’être utilisée, une couleur doit atteindre un contraste de 4,5:1 avec le fond. Sinon, les variantes normale et vive sont échangées, et si aucune ne convient, rien n’est dessiné. Le texte atténué, comme les horodatages, est dérivé du premier plan et du fond à 5:1 ou plus, au lieu d’utiliser la couleur ANSI 8, souvent trop sombre. Les couleurs résolues sont mises en cache par palette, si bien qu’une image ne calcule rien de nouveau.

## Pas encore fait

Au 28 novembre 2026 : charger votre propre fichier de règles dans l’application, un réglage par session ou par dossier, des jeux de règles pour Junos, FortiOS, PAN-OS et Check Point, et un benchmark du temps d’image. Tous sont des points ouverts sous TERM-015 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml).
