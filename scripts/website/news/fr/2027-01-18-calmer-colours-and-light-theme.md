---
title: Des couleurs d’environnement plus calmes et un thème Light plus doux
slug: calmer-colours-and-light-theme
publish: 2027-01-18
summary: Dans les listes, seule la production garde sa plaque rouge, staging et lab sont plus discrets, et le thème Light perd son blanc pur, contraste testé.
image: assets/crops/hero-hosts-light.png
image_alt: Détail lisible de la page Hosts en thème clair, avec la recherche et des cartes marquées PROD et STG.
image_full: assets/shots1120/hosts-light.png
image_caption: La page Hosts dans le thème Light. Données de démonstration fictives.
source: 89d61db96ba7
---

Quand chaque ligne d’une liste porte une étiquette colorée, aucune ne ressort. Le 28 novembre 2026, MyTerm a changé l’apparence des environnements dans les listes et adouci son thème Light. La couleur qui compte le plus, le rouge de la production, a désormais moins de concurrence.

## Des listes plus calmes

Le changement est arrivé dans [b21e3a0](https://github.com/smodugno/MyTerm/commit/b21e3a0). Dans la barre latérale, les cartes et la vue en liste de Hosts, et la liste des tunnels :

- **PROD garde sa plaque teintée.** C’est le seul environnement à la garder.
- **Staging et lab deviennent un petit carré coloré plus un libellé gris**, alignés à droite dans une seule colonne, pour qu’ils s’alignent au lieu de former un bord irrégulier.
- **Seules les cartes PROD ont le bord rouge.** Les résumés de groupe listent la production en premier.
- **Un dossier replié qui contient de la production affiche « N prod »**, si bien qu’on ne peut pas cacher un hôte de production en repliant son dossier.
- Une session ouverte est un petit anneau au lieu d’un point vert, et les cartes ne répètent plus l’icône de connexion pour SSH.

Les dossiers ont reçu une icône de dossier ardoise pleine, dans la même colonne que les icônes de session. Les lignes de la barre latérale occupent désormais toute la largeur, et la colonne d’adresse n’apparaît que si la barre latérale fait au moins 320 px de large.

Là où la sécurité en dépend, rien n’a changé : la bande d’identité, l’onglet, la palette, les confirmations et l’en-tête de l’éditeur de session sont exactement comme avant.

## Un thème Light plus doux

Le thème Light est environ 5 % plus sombre, sans surfaces d’un blanc pur et avec des cartes sans bordure ([e29c7ae](https://github.com/smodugno/MyTerm/commit/e29c7ae)). Le fond clair du terminal est passé de `#FCFCFA` à `#F0EFEB`, et sept couleurs ANSI vives ont été remplacées pour rester lisibles dessus ([2396081](https://github.com/smodugno/MyTerm/commit/2396081)).

## Le contraste est un test, pas une promesse

MyTerm propose les thèmes Dark, Light, High contrast et Follow system depuis le 27 novembre ([0e22e30](https://github.com/smodugno/MyTerm/commit/0e22e30)). Les couleurs sont des rôles associés à chaque thème en un seul endroit, et un test vérifie chaque thème : 4,5:1 pour le texte (7:1 en contraste élevé) et 3:1 pour les bordures des contrôles.

Le nouveau travail a étendu ce test aux lignes survolées et sélectionnées, pour le texte, les marques d’environnement et les plaques. Il échoue sur les anciennes couleurs Light : la marque de staging sur une ligne survolée était à 2,89:1, sous la limite de 3:1. Il passe sur les nouvelles. Les quelques paires de couleurs exemptées sont nommées dans le test au lieu d’être ignorées en silence. Le schéma clair du terminal a sa propre vérification de contraste, qui fixe aussi le nouveau fond.

## Pas encore fait

Au 28 novembre 2026, la fonction des thèmes (APP-002 dans [features.toml](https://github.com/smodugno/MyTerm/blob/main/docs/features.toml)) est en cours : des couleurs d’accent choisies et l’import de schémas de terminal sont encore prévus.
